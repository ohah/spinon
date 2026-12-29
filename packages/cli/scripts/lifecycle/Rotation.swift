import XCTest

@MainActor
final class Rotation: XCTestCase {
    private static let identifier = "SPINON_TEST_APP"
    private let app = XCUIApplication(bundleIdentifier: Rotation.identifier)

    func testRead() throws {
        try record("portrait")
    }

    func testTap() throws {
        tap(1)
        try record("recovered")
    }

    func testCycle() throws {
        let device = XCUIDevice.shared
        defer { device.orientation = .portrait }
        device.orientation = .landscapeLeft
        XCTAssertEqual(device.orientation, .landscapeLeft)
        try record("wide")
        tap(4)
        try record("pressed")
        device.press(.home)
        let transition = observeBackground()
        XCTAssertTrue(["background", "suspended"].contains(transition.last ?? ""), "홈 전환 실패 \(transition)")
        app.activate()
        try record("active", transition: transition)
        device.orientation = .portrait
        XCTAssertEqual(device.orientation, .portrait)
        try record("portrait")
    }

    // 홈 앱의 전면 상태와 두 참조의 백그라운드 상태를 한 표본에서 확인한다.
    private func observeBackground() -> [String] {
        let clock = ProcessInfo.processInfo
        let deadline = clock.systemUptime + 5
        var states: [String] = []
        while clock.systemUptime < deadline {
            let before = app.state
            let home = XCUIApplication(bundleIdentifier: "com.apple.springboard").state
            let fresh = XCUIApplication(bundleIdentifier: Rotation.identifier).state
            let current = app.state
            if clock.systemUptime > deadline { break }
            let samples = [before, fresh, current]
            if samples.contains(.notRunning) { return states + ["terminated"] }
            if home == .runningForeground && samples.allSatisfy({
                $0 == .runningBackground || $0 == .runningBackgroundSuspended
            }) {
                return states + ["home", current == .runningBackground ? "background" : "suspended"]
            }
            let state = samples.contains(.runningForeground) ? "foreground" : "unknown"
            if states.last != state { states.append(state) }
            // 앱 상태 변경 통지가 메인 스레드에서 처리될 기회를 준다.
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
        }
        return states + ["timeout"]
    }

    private func tap(_ count: Int) {
        let button = app.buttons["증가"]
        XCTAssertTrue(button.isHittable)
        button.tap(withNumberOfTaps: count, numberOfTouches: 1)
    }

    private func record(_ phase: String, transition: [String]? = nil) throws {
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 8))
        XCTAssertTrue(app.staticTexts["회전 시험"].waitForExistence(timeout: 8))
        Thread.sleep(forTimeInterval: 0.4)
        XCTAssertEqual(app.buttons.count, 1)
        let button = app.buttons["증가"]
        XCTAssertTrue(button.isEnabled)
        var fields: [String: Any] = [
            "phase": phase, "labels": app.staticTexts.allElementsBoundByIndex.map { $0.label },
            "width": app.frame.width, "height": app.frame.height, "button": button.frame.height,
            "x": button.frame.midX, "y": button.frame.midY
        ]
        if let transition { fields["transition"] = transition }
        let data = try JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys])
        print("SPINON_CYCLE " + String(decoding: data, as: UTF8.self))
    }
}
