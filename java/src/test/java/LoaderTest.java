import com.ricemath.helmholtz.Helmholtz;
import java.nio.file.Path;

/** Isolated process checks for loader selection and actionable failures. */
public final class LoaderTest {
    private LoaderTest() { }
    /** Check loader behavior. @param args shared library path or probe mode @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("bundled")) {
            if (Helmholtz.version().isBlank()) throw new AssertionError("Blank version");
            if (!Helmholtz.class.getProtectionDomain().getCodeSource().getLocation().getPath().endsWith(".jar"))
                throw new AssertionError("Binding was not loaded from the jar");
            try (var files = java.nio.file.Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                var directories = files.toList();
                if (directories.size() != 1) throw new AssertionError("Expected one private extraction directory");
                Path directory = directories.getFirst();
                if (java.nio.file.FileSystems.getDefault().supportedFileAttributeViews().contains("posix")
                    && !java.nio.file.Files.getPosixFilePermissions(directory).equals(
                        java.nio.file.attribute.PosixFilePermissions.fromString("rwx------")))
                    throw new AssertionError("Extraction directory is not private");
                if (!java.nio.file.Files.isRegularFile(directory.resolve(System.mapLibraryName("ricemath_helmholtz_capi"))))
                    throw new AssertionError("Jar native library was not extracted");
            }
            System.out.println("private bundled library loaded");
            return;
        }
        if (args[0].equals("unsupported")) {
            // Initialize the JDK linker before simulating an unavailable jar platform.
            Class.forName("com.ricemath.helmholtz.Helmholtz");
            System.setProperty("os.name", "FreeBSD");
            System.setProperty("os.arch", "unsupported");
            try {
                Helmholtz.version();
                throw new AssertionError("Unsupported platform loaded a library");
            } catch (UnsatisfiedLinkError e) {
                if (!e.getMessage().contains("freebsd-unsupported")
                    || !e.getMessage().contains("ricemath.helmholtz.lib")) throw e;
                System.out.println("unsupported platform explained");
            }
            return;
        }
        if (args[0].equals("probe")) {
            try {
                if (Helmholtz.version().isBlank()) throw new AssertionError("Blank version");
                System.out.println("loaded");
            } catch (UnsatisfiedLinkError e) {
                if (!e.getMessage().contains("ricemath.helmholtz.lib")
                    || !e.getMessage().contains(System.mapLibraryName("ricemath_helmholtz_capi"))) throw e;
                System.out.println("missing library explained");
            }
            return;
        }
        String executable = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        String library = Path.of(args[0]).toAbsolutePath().toString();
        for (int route = 0; route < 5; route++) {
            String property = route == 0 ? library : "/missing-ricemath-java-library";
            var command = new java.util.ArrayList<String>();
            command.addAll(java.util.List.of(executable, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.helmholtz.lib=" + property, "-Djava.library.path="
                    + (route == 2 ? Path.of(library).getParent() : "/missing-ricemath-java-directory"),
                "-cp", System.getProperty("java.class.path"), "LoaderTest", "probe"));
            if (route == 4) {
                Path classes = Path.of("target/java");
                Path jar = classes.resolve("loader-resource.jar");
                try (var zip = new java.util.zip.ZipOutputStream(java.nio.file.Files.newOutputStream(jar));
                     var paths = java.nio.file.Files.walk(classes)) {
                    for (Path file : paths.filter(p -> p.toString().endsWith(".class")).toList()) {
                        zip.putNextEntry(new java.util.zip.ZipEntry(classes.relativize(file).toString().replace('\\', '/')));
                        java.nio.file.Files.copy(file, zip);
                        zip.closeEntry();
                    }
                    zip.putNextEntry(new java.util.zip.ZipEntry("com/ricemath/helmholtz/native/"
                        + System.mapLibraryName("ricemath_helmholtz_capi")));
                    java.nio.file.Files.copy(Path.of(library), zip);
                    zip.closeEntry();
                }
                command.set(command.indexOf("-cp") + 1, jar.toString());
            }
            var builder = new ProcessBuilder(command).redirectErrorStream(true);
            builder.environment().remove("RICEMATH_HELMHOLTZ_LIB");
            if (route == 0) builder.environment().put("RICEMATH_HELMHOLTZ_LIB", "/missing-environment-library");
            if (route == 1) builder.environment().put("RICEMATH_HELMHOLTZ_LIB", library);
            var process = builder.start();
            String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
            if (process.waitFor() != 0 || !output.strip().equals(route == 3 ? "missing library explained" : "loaded"))
                throw new AssertionError("Loader route " + route + ": " + output);
        }
        System.out.println("Java loader: property, environment, jar resource, system path and missing library passed");
    }
}
