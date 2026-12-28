import RiceMathHelmholtz
import XCTest

final class ErrorTests: XCTestCase {
    func testRejectedInputGivesKindAndField() {
        XCTAssertThrowsError(try Helmholtz.waterViscosity(t: -1.0, rho: 998.0)) { error in
            guard let fault = error as? HelmholtzError else { return XCTFail("wrong type") }
            XCTAssertEqual(fault.kind, .invalidInput)
            XCTAssertEqual(fault.field, "t")
            XCTAssertFalse(fault.reason.isEmpty)
            XCTAssertEqual(fault.code & 255, HelmholtzErrorKind.invalidInput.rawValue)
            XCTAssertEqual(Helmholtz.errorKind(code: fault.code), .invalidInput)
            XCTAssertTrue(fault.description.contains("invalidInput"))
        }
    }

    func testFloatCallGivesTheSameKind() {
        XCTAssertThrowsError(try Helmholtz.sublimationPressure(t: Float(10.0))) { error in
            XCTAssertEqual((error as? HelmholtzError)?.kind, .invalidInput)
        }
    }

    func testNotANumberIsRejected() {
        XCTAssertThrowsError(try Helmholtz.waterViscosity(t: .nan, rho: 998.0))
    }

    func testWrongArrayLengthIsRejected() {
        XCTAssertThrowsError(
            try Helmholtz.waterViscosityPropagate(value: [300.0, 998.0], stdDev: [1.0])
        ) { error in
            XCTAssertEqual((error as? HelmholtzError)?.field, "std_dev")
        }
    }

    func testPlainCallsWork() throws {
        XCTAssertGreaterThan(try Helmholtz.sublimationPressure(t: 250.0), 0)
        XCTAssertGreaterThan(try Helmholtz.sublimationPressure(t: Float(250.0)), 0)
        XCTAssertFalse(Helmholtz.version().isEmpty)
        XCTAssertEqual(Helmholtz.errorKindName(code: 1), "invalid_input")
    }
}
