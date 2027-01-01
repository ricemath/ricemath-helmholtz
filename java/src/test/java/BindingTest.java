import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.HelmholtzException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Header coverage and native error checks. */
public final class BindingTest {
    private BindingTest() { }
    /** Run the binding checks. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_helmholtz.h"));
        var declarations = Pattern.compile("\\b(rm_helmholtz_\\w+)\\(").matcher(header);
        int count = 0;
        while (declarations.find()) {
            // The forms of this language come with its own task.
            if (declarations.group(1).matches(".*_(ratio|i64)$")
                && header.contains(declarations.group(1).replaceFirst("_(ratio|i64)$", "") + "(")) continue;
            String name = declarations.group(1).replace("rm_helmholtz_", "").replaceFirst("_f32$", "");
            StringBuilder camel = new StringBuilder();
            boolean upper = false;
            for (char c : name.toCharArray()) {
                if (c == '_') { upper = true; continue; }
                camel.append(upper ? Character.toUpperCase(c) : c);
                upper = false;
            }
            String method = camel.toString();
            boolean f32 = declarations.group(1).endsWith("_f32");
            if (Arrays.stream(Helmholtz.class.getMethods()).noneMatch(m -> m.getName().equals(method)
                && Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t.getTypeName().contains("F32")) == f32)) {
                throw new AssertionError("Missing method: " + declarations.group(1));
            }
            count++;
        }
        if (count < 80) throw new AssertionError("Incomplete header coverage");
        if (Helmholtz.errorKind(513) != HelmholtzException.Kind.INVALID_INPUT
            || !Helmholtz.errorKindName(513).equals("invalid_input") || Helmholtz.version().isBlank())
            throw new AssertionError("Diagnostic exports");
        var ideal = new Helmholtz.Ideal(0, 0, 1,
            new Helmholtz.IdealPower[0], new Helmholtz.PlanckEinstein[0]);
        try {
            Helmholtz.alpha0(ideal, 0.0, 1.0);
            throw new AssertionError("Expected invalid input");
        } catch (HelmholtzException error) {
            if (error.kind() != HelmholtzException.Kind.INVALID_INPUT || !error.field().equals("delta")
                || error.position() != 1 || error.reason().isBlank()) throw new AssertionError(error);
        }
        var terms = new Helmholtz.PowerTerm[65];
        Arrays.fill(terms, new Helmholtz.PowerTerm(1, 1, 1, 0, 0));
        try {
            Helmholtz.powerTerms(terms, 1.0, 1.0);
            throw new AssertionError("Expected length error");
        } catch (HelmholtzException error) {
            if ((error.set() & 3) != 3 || error.expected() != 64 || error.found() != 65)
                throw new AssertionError("Missing count details", error);
        }
        double[] output = {123};
        try {
            Helmholtz.reducingLj(new double[]{1}, new Helmholtz.PureCritical[0],
                new Helmholtz.LjPair[0], output, new double[1]);
            throw new AssertionError("Expected shape check");
        } catch (IllegalArgumentException expected) {
            if (output[0] != 123) throw new AssertionError("Failed call changed output");
        }
        if (!Double.isFinite(Helmholtz.alpha0(ideal, 1.0, 1.0).a())) throw new AssertionError("Process did not recover");
        System.out.println("Java header coverage: " + count + " exports");
    }
}
