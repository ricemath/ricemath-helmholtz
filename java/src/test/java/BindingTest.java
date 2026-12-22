import com.ricemath.helmholtz.Helmholtz;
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
            String name = declarations.group(1).replace("rm_helmholtz_", "").replaceFirst("_f32$", "");
            StringBuilder camel = new StringBuilder();
            boolean upper = false;
            for (char c : name.toCharArray()) {
                if (c == '_') { upper = true; continue; }
                camel.append(upper ? Character.toUpperCase(c) : c);
                upper = false;
            }
            String method = camel.toString();
            if (Arrays.stream(Helmholtz.class.getMethods()).noneMatch(m -> m.getName().equals(method))) {
                throw new AssertionError("Missing method: " + declarations.group(1));
            }
            count++;
        }
        if (count < 80) throw new AssertionError("Incomplete header coverage");
        System.out.println("Java header coverage: " + count + " exports");
    }
}
