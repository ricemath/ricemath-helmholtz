import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Each C function needs a call in a wrapper or a line in not-in-this-package.tsv.
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let root = repositoryRoot()
        let sources = root.appendingPathComponent("swift/Sources/RiceMathHelmholtz")
        var code = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: sources.path)
        where file.hasSuffix(".swift") {
            code += try readText(sources.appendingPathComponent(file))
        }
        let table = try readText(root.appendingPathComponent("swift/not-in-this-package.tsv"))
        var reasons: [String: String] = [:]
        for line in table.split(separator: "\n") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "a line of the table needs a function and a reason")
            if cells.count == 2 { reasons[String(cells[0])] = String(cells[1]) }
        }
        var missing: [String] = []
        for name in names where !code.contains("= \(name)(") && !code.contains(" \(name)(") {
            if reasons[name]?.isEmpty != false { missing.append(name) }
        }
        XCTAssertTrue(missing.isEmpty, "functions with no call and no reason: \(missing)")
        for name in reasons.keys where code.contains("= \(name)(") {
            XCTFail("\(name) has a call and a line in the table of missing functions")
        }
        for name in reasons.keys where !names.contains(name) {
            XCTFail("\(name) is in the table but not in the headers")
        }
        print("coverage: \(names.count - reasons.count) functions wrapped, \(reasons.count) listed")
    }
}
