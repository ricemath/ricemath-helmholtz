import Foundation
import RiceMathHelmholtz
import XCTest

final class ReferenceTests: XCTestCase {
    private let terms = [
        AncillaryTerm(n: -4.0, t: 1.5), AncillaryTerm(n: 1.25, t: 2.5),
        AncillaryTerm(n: 0.75, t: 1.75),
    ]
    private let tCrit = 250.0
    private let xCrit = 2.0e6

    private func close(_ a: Double, _ b: Double) -> Bool {
        abs(a - b) <= 1e-9 * abs(b)
    }

    private func ice(_ name: String) -> Int32 {
        switch name.dropFirst("melting_pressure_".count) {
        case "Ih": return 0
        case "III": return 1
        case "V": return 2
        case "VI": return 3
        default: return 4
        }
    }

    private func plain(_ name: String, _ t: Double) throws -> Double {
        let (a, b, c) = (terms, tCrit, xCrit)
        switch name {
        case "ancillary_pressure": return try Helmholtz.ancillaryPressure(terms: a, tCrit: b, pCrit: c, t: t)
        case "ancillary_pressure_dt": return try Helmholtz.ancillaryPressureDt(terms: a, tCrit: b, pCrit: c, t: t)
        case "ancillary_liquid_density": return try Helmholtz.ancillaryLiquidDensity(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "ancillary_liquid_density_dt": return try Helmholtz.ancillaryLiquidDensityDt(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "ancillary_vapor_density": return try Helmholtz.ancillaryVaporDensity(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "ancillary_vapor_density_dt": return try Helmholtz.ancillaryVaporDensityDt(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "surface_tension": return try Helmholtz.surfaceTension(terms: a, tCrit: b, t: t)
        case "surface_tension_dt": return try Helmholtz.surfaceTensionDt(terms: a, tCrit: b, t: t)
        case "sublimation_pressure": return try Helmholtz.sublimationPressure(t: t)
        default: return try Helmholtz.meltingPressure(ice: ice(name), t: t)
        }
    }

    private func measured(_ name: String, _ t: Measured) throws -> MeasuredOut {
        let (a, b, c) = (terms, tCrit, xCrit)
        switch name {
        case "ancillary_pressure": return try Helmholtz.ancillaryPressure(terms: a, tCrit: b, pCrit: c, t: t)
        case "ancillary_pressure_dt": return try Helmholtz.ancillaryPressureDt(terms: a, tCrit: b, pCrit: c, t: t)
        case "ancillary_liquid_density": return try Helmholtz.ancillaryLiquidDensity(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "ancillary_liquid_density_dt": return try Helmholtz.ancillaryLiquidDensityDt(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "ancillary_vapor_density": return try Helmholtz.ancillaryVaporDensity(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "ancillary_vapor_density_dt": return try Helmholtz.ancillaryVaporDensityDt(terms: a, tCrit: b, rhoCrit: c, t: t)
        case "surface_tension": return try Helmholtz.surfaceTension(terms: a, tCrit: b, t: t)
        case "surface_tension_dt": return try Helmholtz.surfaceTensionDt(terms: a, tCrit: b, t: t)
        case "sublimation_pressure": return try Helmholtz.sublimationPressure(t: t)
        default: return try Helmholtz.meltingPressure(ice: ice(name), t: t)
        }
    }

    private func gradient(_ name: String, _ t: Double, _ u: Double) throws -> Double {
        let (a, b, c) = (terms, tCrit, xCrit)
        let v = [t], s = [u]
        let result: Propagated
        switch name {
        case "ancillary_pressure": result = try Helmholtz.ancillaryPressurePropagate(terms: a, tCrit: b, pCrit: c, value: v, stdDev: s)
        case "ancillary_pressure_dt": result = try Helmholtz.ancillaryPressureDtPropagate(terms: a, tCrit: b, pCrit: c, value: v, stdDev: s)
        case "ancillary_liquid_density": result = try Helmholtz.ancillaryLiquidDensityPropagate(terms: a, tCrit: b, rhoCrit: c, value: v, stdDev: s)
        case "ancillary_liquid_density_dt": result = try Helmholtz.ancillaryLiquidDensityDtPropagate(terms: a, tCrit: b, rhoCrit: c, value: v, stdDev: s)
        case "ancillary_vapor_density": result = try Helmholtz.ancillaryVaporDensityPropagate(terms: a, tCrit: b, rhoCrit: c, value: v, stdDev: s)
        case "ancillary_vapor_density_dt": result = try Helmholtz.ancillaryVaporDensityDtPropagate(terms: a, tCrit: b, rhoCrit: c, value: v, stdDev: s)
        case "surface_tension": result = try Helmholtz.surfaceTensionPropagate(terms: a, tCrit: b, value: v, stdDev: s)
        case "surface_tension_dt": result = try Helmholtz.surfaceTensionDtPropagate(terms: a, tCrit: b, value: v, stdDev: s)
        case "sublimation_pressure": result = try Helmholtz.sublimationPressurePropagate(value: v, stdDev: s)
        default: result = try Helmholtz.meltingPressurePropagate(ice: ice(name), value: v, stdDev: s)
        }
        return result.gradient[0]
    }

    func testUncertainReferenceRows() throws {
        let path = repositoryRoot().appendingPathComponent("tests/data/uncertain_reference.tsv")
        var rows = 0
        for line in try readText(path).split(separator: "\n") {
            let f = line.split(separator: "\t").map(String.init)
            guard f[0] == "anc" || f[0] == "wat" else { continue }
            let t = try XCTUnwrap(Double(f[2])), u = try XCTUnwrap(Double(f[3]))
            let want = try XCTUnwrap(Double(f[4])), slope = try XCTUnwrap(Double(f[5]))
            _ = want
            let grad = try XCTUnwrap(Double(f[4])), sd = slope
            let result = try measured(f[1], Measured(value: t, stdDev: u))
            let exact = try plain(f[1], t)
            XCTAssertEqual(result.value.bitPattern, exact.bitPattern, "\(line) value bits")
            XCTAssertTrue(close(result.stdDev, sd), "\(line) std dev \(result.stdDev)")
            XCTAssertEqual(result.note, 0)
            XCTAssertTrue(close(try gradient(f[1], t, u), grad), "\(line) gradient")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0, "no row of the reference table was replayed")
        print("uncertain reference: \(rows) rows replayed")
    }

    func testFloatAndPlainCallsAgree() throws {
        let d = try Helmholtz.sublimationPressure(t: 250.0)
        let s = try Helmholtz.sublimationPressure(t: Float(250.0))
        XCTAssertLessThanOrEqual(abs(Double(s) - d), 1e-5 * d)
        let m = try Helmholtz.sublimationPressure(t: Measured(value: 250.0, stdDev: 0.0))
        XCTAssertEqual(m.value.bitPattern, d.bitPattern)
        XCTAssertEqual(m.stdDev, 0.0)
        let mf = try Helmholtz.sublimationPressure(t: MeasuredF32(value: 250.0, stdDev: 0.5))
        XCTAssertGreaterThan(mf.stdDev, 0)
    }
}
