import Foundation

/// The root of the repository, found from the place of this file.
func repositoryRoot(_ file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

/// The names of the C functions in the headers, read when the test runs.
func headerFunctionNames() throws -> [String] {
    var names: [String] = []
    for header in ["ricemath_helmholtz.h", "ricemath_helmholtz_uncertain.h"] {
        let text = try readText(repositoryRoot().appendingPathComponent("capi/include/" + header))
        for line in text.split(separator: "\n") {
            guard line.hasPrefix("int32_t rm_helmholtz_") || line.hasPrefix("const char * rm_helmholtz_")
            else { continue }
            guard let open = line.firstIndex(of: "("),
                  let start = line[..<open].range(of: "rm_helmholtz_")
            else { continue }
            names.append(String(line[start.lowerBound..<open]))
        }
    }
    return names
}
