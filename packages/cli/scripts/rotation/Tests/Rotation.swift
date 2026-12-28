import XCTest

// 수집기가 전용 기기에 새로 설치한 앱의 번들 ID로 치환한다.
@MainActor
final class Rotation: XCTestCase {
    private let app = XCUIApplication(bundleIdentifier: "SPINON_TEST_APP")

    func testInitial() throws { try record(0) }
    func testFirst() throws { try press(1) }
    func testSecond() throws { try press(2) }
    func testThird() throws { try press(3) }
    func testFourth() throws { try press(4) }

    func testLandscape() throws {
        setOrientation(.landscapeLeft)
        try record(1)
    }

    func testResume() throws {
        XCUIDevice.shared.press(.home)
        XCTAssertTrue(app.wait(for: .runningBackground, timeout: 5) ||
                      app.state == .runningBackgroundSuspended)
        app.activate()
        try record(2)
    }

    func testPortrait() throws {
        setOrientation(.portrait)
        try record(3)
    }

    func testRestore() {
        setOrientation(.portrait)
    }

    private func setOrientation(_ orientation: UIDeviceOrientation) {
        let device = XCUIDevice.shared
        device.orientation = orientation
        XCTAssertEqual(device.orientation, orientation)
    }

    private func press(_ count: Int) throws {
        let button = app.buttons["증가"]
        XCTAssertTrue(button.isHittable)
        button.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        try record(count)
    }

    private func record(_ count: Int) throws {
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 8))
        let text = "입력 " + Array(repeating: String(count), count: 3).joined(separator: " ")
        XCTAssertTrue(app.staticTexts[text].waitForExistence(timeout: 8))
        XCTAssertEqual(app.buttons.count, 1)
        let elements = [app] + app.staticTexts.allElementsBoundByIndex + [app.buttons["증가"]]
        let rows: [[String: Any]] = elements.map { element in
            let box = element.frame
            let role = element.elementType == .application ? "AXApplication" :
                (element.elementType == .button ? "AXButton" : "AXStaticText")
            return ["label": element.label, "role": role, "enabled": element.isEnabled,
                    "frame": ["x": box.minX, "y": box.minY, "width": box.width, "height": box.height]]
        }
        let data = try JSONSerialization.data(withJSONObject: rows, options: [.sortedKeys])
        print("SPINON_SCREEN " + String(decoding: data, as: UTF8.self))
    }
}
