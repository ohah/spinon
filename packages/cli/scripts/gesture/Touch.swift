import XCTest

@MainActor
final class Touch: XCTestCase {
    func testTwoTouches() throws {
        let app = XCUIApplication(bundleIdentifier: "SPINON_TEST_APP")
        app.activate()
        let button = app.buttons["처음"]
        XCTAssertTrue(button.waitForExistence(timeout: 10))
        XCTAssertTrue(button.isHittable)
        XCTAssertTrue(app.staticTexts["호출 0 0 0"].exists)
        let frame = button.frame
        button.twoFingerTap()
        Thread.sleep(forTimeInterval: 0.6)
        XCTAssertTrue(app.staticTexts["호출 0 0 0"].exists)
        XCTAssertTrue(app.staticTexts["대상 0"].exists)
        XCTAssertTrue(button.isHittable)
        XCTAssertEqual(button.frame, frame)
        print("SPINON_TOUCH 처음 다중접촉=0")
        button.tap()
        XCTAssertTrue(app.staticTexts["호출 1 0 0"].waitForExistence(timeout: 8))
        XCTAssertTrue(app.buttons["최종"].waitForExistence(timeout: 10))
        XCTAssertTrue(app.staticTexts["호출 1 0 0"].exists)
        print("SPINON_TOUCH 최종 정상=1")
    }
}
