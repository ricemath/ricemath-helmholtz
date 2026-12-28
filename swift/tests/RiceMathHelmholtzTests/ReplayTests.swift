import Dispatch
import Foundation
import RiceMathHelmholtz
import XCTest

/// Collects failures from several threads.
final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [String] = []

    func add(_ text: String) {
        lock.lock()
        items.append(text)
        lock.unlock()
    }

    var all: [String] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}

/// Runs one row of the fixture stream; returns a text when the row fails.
func replayRow(_ line: String) -> String? {
    let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
    guard row.count >= 8, let k = Int(row[2]), let code = Int(row[6]) else {
        return "bad row: \(line)"
    }
    let single = row[1] == "24"
    var cursor = Cursor(row[4])
    do {
        let actual = try replayCall(k, single: single, &cursor)
        if code != 0 { return "expected a rejection: \(line)" }
        if cursor.remaining != 0 { return "input values left over: \(line)" }
        let expected = Cursor(row[5]).values
        if actual.count != expected.count { return "result shape: \(line)" }
        for (got, want) in zip(actual, expected) where got.bitPattern != want.bitPattern {
            return "\(replayNames[k]) got \(got) expected \(want): \(row[3])"
        }
    } catch let fault as HelmholtzError {
        let field = fault.field.isEmpty ? "-" : fault.field
        if code == 0 { return "unexpected error \(fault): \(line)" }
        if Int(fault.kind.rawValue) != code & 255 || field != row[7] {
            return "wrong error \(fault) for code \(code) field \(row[7]): \(line)"
        }
    } catch {
        return "unknown failure \(error): \(line)"
    }
    return nil
}

final class ReplayTests: XCTestCase {
    private func streamLines() throws -> [String] {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_FIXTURE_RESULTS"] else {
            XCTFail("the variable RICEMATH_FIXTURE_RESULTS is not set")
            return []
        }
        let text = try readText(URL(fileURLWithPath: path))
        return text.split(separator: "\n", omittingEmptySubsequences: true).map(String.init)
    }

    func testReplayOfTheFixtureStreamIsBitEqual() throws {
        let lines = try streamLines()
        XCTAssertFalse(lines.isEmpty, "the fixture stream is empty")
        var count = 0
        var seen = Set<String>()
        var failures: [String] = []
        for line in lines {
            if line.hasPrefix("END ") {
                XCTAssertEqual(Int(line.dropFirst(4)), count, "END count")
                continue
            }
            if let fault = replayRow(line) { failures.append(fault) }
            let row = line.split(separator: "\t")
            seen.insert("\(row[1]) \(row[2])")
            count += 1
        }
        XCTAssertEqual(lines.last, "END \(count)", "the stream has no END line")
        XCTAssertTrue(failures.isEmpty, "failed rows: \(failures.prefix(5))")
        for k in replayNames.indices {
            XCTAssertTrue(seen.contains("23 \(k)") || seen.contains("24 \(k)"), "no row for \(replayNames[k])")
            XCTAssertTrue(seen.contains("24 \(k)"), "no float row for \(replayNames[k])")
            XCTAssertTrue(seen.contains("23 \(k)"), "no double row for \(replayNames[k])")
        }
        let wrapped = Set(replayNames.map { "rm_helmholtz_" + $0 })
        let listed = try headerFunctionNames().filter { name in
            !wrapped.contains(name.replacingOccurrences(of: "_f32", with: ""))
        }
        print("no replay data (the fixture stream holds none for these): \(listed.count) functions")
        for name in listed { print("no replay data: \(name)") }
        print("replayed \(count) rows with equal bits")
    }

    func testFourThreadsReplayTheSameRows() throws {
        let lines = try streamLines()
        let samples = Array(lines.filter { $0.hasPrefix("R\t") && $0.split(
            separator: "\t", omittingEmptySubsequences: false)[6] == "0" }.prefix(16))
        XCTAssertFalse(samples.isEmpty, "no successful row to replay")
        let failures = Failures()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for sample in samples {
                if let fault = replayRow(sample) { failures.add(fault) }
            }
        }
        XCTAssertTrue(failures.all.isEmpty, "thread failures: \(failures.all.prefix(3))")
    }
}
