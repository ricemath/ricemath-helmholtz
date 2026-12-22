import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Isolated checks of the distributable jar, without an external library. */
public final class JarTest {
    private JarTest() { }
    /** Run jar checks. @param args jar and replay fixture paths @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target"), "jar-test-");
        try {
            for (boolean missing : new boolean[]{false, true}) {
                var command = new ArrayList<>(List.of(
                    Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                    "--enable-native-access=ALL-UNNAMED", "-Djava.io.tmpdir=" + temporary.toAbsolutePath()));
                if (missing) command.addAll(List.of("-Dos.name=FreeBSD", "-Dos.arch=unsupported"));
                command.addAll(List.of("-cp", args[0] + java.io.File.pathSeparator
                    + System.getProperty("java.class.path"), missing ? "LoaderTest" : "ReplayTest",
                    missing ? "unsupported" : args[1]));
                var builder = new ProcessBuilder(command).redirectErrorStream(true);
                for (String variable : List.of("RICEMATH_HELMHOLTZ_LIB", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS",
                        "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH", "CLASSPATH"))
                    builder.environment().remove(variable);
                var process = builder.start();
                String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
                if (process.waitFor() != 0 || !output.contains(missing ? "unsupported platform explained" : "fixture rows"))
                    throw new AssertionError(output);
                System.out.print(output);
                try (var files = Files.list(temporary)) {
                    if (files.findAny().isPresent()) throw new AssertionError("Extracted library was not removed");
                }
            }
        } finally {
            Files.delete(temporary);
        }
        System.out.println("Java jar: bundled replay, unsupported platform and process cleanup passed");
    }
}
