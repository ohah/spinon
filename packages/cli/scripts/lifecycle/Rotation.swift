import XCTest

@MainActor
final class Rotation: XCTestCase {
    private let app = XCUIApplication(bundleIdentifier: "SPINON_TEST_APP")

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
        XCTAssertTrue(app.wait(for: .runningBackground, timeout: 5) ||
                      app.state == .runningBackgroundSuspended)
        app.activate()
        try record("active")
        device.orientation = .portrait
        XCTAssertEqual(device.orientation, .portrait)
        try record("portrait")
    }

    private func tap(_ count: Int) {
        let button = app.buttons["증가"]
        XCTAssertTrue(button.isHittable)
        button.tap(withNumberOfTaps: count, numberOfTouches: 1)
    }

    private func record(_ phase: String) throws {
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 8))
        XCTAssertTrue(app.staticTexts["회전 시험"].waitForExistence(timeout: 8))
        Thread.sleep(forTimeInterval: 0.4)
        XCTAssertEqual(app.buttons.count, 1)
        let button = app.buttons["증가"]
        XCTAssertTrue(button.isEnabled)
        let fields: [String: Any] = [
            "phase": phase, "labels": app.staticTexts.allElementsBoundByIndex.map { $0.label },
            "width": app.frame.width, "height": app.frame.height, "button": button.frame.height,
            "x": button.frame.midX, "y": button.frame.midY
        ]
        let data = try JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys])
        print("SPINON_CYCLE " + String(decoding: data, as: UTF8.self))
    }
}
