import com.ricemath.helmholtz.Helmholtz;
import java.nio.file.Path;

/** Isolated process checks for loader selection and actionable failures. */
public final class LoaderTest {
    private LoaderTest() { }
    /** Check loader behavior. @param args shared library path or probe mode @throws Exception on failure */
    public static void main(String[] args) throws Exception {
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
        for (int route = 0; route < 4; route++) {
            String property = route == 0 ? library : "/missing-ricemath-java-library";
            var command = new java.util.ArrayList<String>();
            command.addAll(java.util.List.of(executable, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.helmholtz.lib=" + property, "-Djava.library.path="
                    + (route == 2 ? Path.of(library).getParent() : "/missing-ricemath-java-directory"),
                "-cp", System.getProperty("java.class.path"), "LoaderTest", "probe"));
            var builder = new ProcessBuilder(command).redirectErrorStream(true);
            builder.environment().remove("RICEMATH_HELMHOLTZ_LIB");
            if (route == 0) builder.environment().put("RICEMATH_HELMHOLTZ_LIB", "/missing-environment-library");
            if (route == 1) builder.environment().put("RICEMATH_HELMHOLTZ_LIB", library);
            var process = builder.start();
            String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
            if (process.waitFor() != 0 || !output.strip().equals(route == 3 ? "missing library explained" : "loaded"))
                throw new AssertionError("Loader route " + route + ": " + output);
        }
        System.out.println("Java loader: property, environment, system path and missing library passed");
    }
}
