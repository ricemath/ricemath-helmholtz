import com.ricemath.helmholtz.Helmholtz;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;

/** Compile and run the complete user-page program and compare its printed output. */
public final class DocumentationTest {
    private DocumentationTest() { }
    private static String block(String text, String language) {
        var matcher = Pattern.compile("```" + language + "\\n(.*?)\\n```", Pattern.DOTALL).matcher(text);
        if (!matcher.find()) throw new AssertionError("Missing " + language + " example");
        return matcher.group(1) + "\n";
    }
    /** Check the exact documented program. @param args library path @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        for (var method : Helmholtz.class.getDeclaredMethods())
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers()) && !page.contains(method.getName() + "("))
                throw new AssertionError("Undocumented method " + method.getName());
        for (String required : List.of("## Release notes", "<!-- user-page -->", "## Errors", "**Languages:**"))
            if (!page.contains(required)) throw new AssertionError("Missing " + required);
        // Existing navigation must still lead readers to the released Java page.
        String oldPages = Files.readString(Path.of("docs/pages/under-construction.md"));
        if (!oldPages.contains("<a id=\"java\"></a>") || !oldPages.contains(
                "[Java page](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md)"))
            throw new AssertionError("Legacy Java navigation has no destination");
        String languages = page.lines().filter(line -> line.startsWith("**Languages:**")).findFirst().orElseThrow();
        if (!languages.contains("[Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md)"))
            throw new AssertionError("Java page must link directly to the available binding");
        var pages = new ProcessBuilder("python3", "tools/check_pages.py").inheritIO().start();
        if (pages.waitFor() != 0) throw new AssertionError("User-page navigation or coverage failed");
        Path directory = Path.of("target/java/example-doc");
        Files.createDirectories(directory);
        Path example = directory.resolve("Example.java");
        Files.writeString(example, block(page, "java"));
        String bin = Path.of(System.getProperty("java.home"), "bin").toString();
        String classpath = System.getProperty("java.class.path");
        var compile = new ProcessBuilder(Path.of(bin, "javac").toString(), "--release", "22", "-Xlint:all", "-Werror",
            "-cp", classpath, "-d", directory.toString(), example.toString()).inheritIO().start();
        if (compile.waitFor() != 0) throw new AssertionError("Documented example does not compile");
        var run = new ProcessBuilder(Path.of(bin, "java").toString(), "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.helmholtz.lib=" + Path.of(args[0]).toAbsolutePath(), "-cp",
            directory + java.io.File.pathSeparator + classpath, "Example").redirectErrorStream(true).start();
        String output = new String(run.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (run.waitFor() != 0 || !output.equals(block(page, "text"))) throw new AssertionError("Documented output: " + output);
        System.out.println("Java documentation: every method listed; exact example and output passed");
    }
}
