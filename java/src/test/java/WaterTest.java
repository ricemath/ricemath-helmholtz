import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.HelmholtzException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Given generated water references, both Java precisions preserve values and errors. */
public final class WaterTest {
    private WaterTest() { }
    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') { upper = true; continue; }
            out.append(upper ? Character.toUpperCase(c) : c); upper = false;
        }
        return out.toString();
    }
    private static Object number(String text, boolean single) {
        text = text.equals("nan") ? "NaN" : text.equals("inf") ? "Infinity" : text.equals("-inf") ? "-Infinity" : text;
        if (single) return Float.valueOf(text);
        return Double.valueOf(text);
    }
    private static Method method(String name, boolean single) {
        return Arrays.stream(Helmholtz.class.getMethods()).filter(m -> m.getReturnType() != com.ricemath.helmholtz.Uncertain.class && m.getName().equals(camel(name))
            && Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class) == single)
            .findFirst().orElseThrow();
    }
    private static void close(double got, String reference, double rel, String row) {
        double expected = Double.parseDouble(reference);
        if (!(Math.abs(got - expected) <= Math.abs(expected) * rel))
            throw new AssertionError(row + ": " + got);
    }
    private static int transport(boolean conductivity, boolean single) throws Exception {
        int checked = 0;
        String name = conductivity ? "water_conductivity" : "water_viscosity";
        for (String line : Files.readAllLines(Path.of("tests/data/" + name + ".tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] a = line.split("\t");
            Object t = number(a[1], single), rho = number(a[2], single);
            Object[] args;
            if (!a[0].endsWith("_enhanced")) args = new Object[]{t, rho};
            else if (!conductivity) args = new Object[]{t, rho, number(a[3], single), number(a[4], single)};
            else if (single) args = new Object[]{t, rho, new Helmholtz.WaterConductivityCriticalF32(
                Float.parseFloat(a[3]), Float.parseFloat(a[4]), Float.parseFloat(a[5]),
                Float.parseFloat(a[6]), Float.parseFloat(a[7]))};
            else args = new Object[]{t, rho, new Helmholtz.WaterConductivityCritical(
                Double.parseDouble(a[3]), Double.parseDouble(a[4]), Double.parseDouble(a[5]),
                Double.parseDouble(a[6]), Double.parseDouble(a[7]))};
            Method m = method(a[0], single);
            double got = ((Number) m.invoke(null, args)).doubleValue();
            int o = conductivity ? 8 : 5;
            double rel = Double.parseDouble(a[o + (single ? 3 : 2)]);
            close(got, a[o], rel, line); close(got, a[o + 1], rel, line);
            args[0] = number("0", single);
            try { m.invoke(null, args); throw new AssertionError("Expected invalid t"); }
            catch (InvocationTargetException e) {
                if (!(e.getCause() instanceof HelmholtzException error)
                    || error.kind() != HelmholtzException.Kind.INVALID_INPUT || !error.field().equals("t")) throw e;
            }
            checked++;
        }
        return checked;
    }
    private static int melting(boolean single) throws Exception {
        int checked = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/water_melting.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] a = line.split("\t");
            int ice = switch (a[1]) { case "Ih" -> 0; case "III" -> 1; case "V" -> 2; case "VI" -> 3; default -> 4; };
            boolean error = !a[3].equals("-");
            double rel = error ? 0 : Double.parseDouble(a[single ? 6 : 5]);
            if (!error && single && (Double.parseDouble(a[4]) < 1e-30 || rel > .05)) continue;
            Object[] args = switch (a[0]) {
                case "melting_range" -> single ? new Object[]{ice, 0f} : new Object[]{ice};
                case "melting_pressure" -> new Object[]{ice, number(a[2], single)};
                default -> new Object[]{number(a[2], single)};
            };
            try {
                Object result = method(a[0], single).invoke(null, args);
                if (error) throw new AssertionError("Expected invalid t: " + line);
                double got;
                if (a[0].equals("melting_range")) {
                    String field = a[2].equals("0") ? "lo" : "hi";
                    got = ((Number) result.getClass().getMethod(field).invoke(result)).doubleValue(); rel = 1e-6;
                } else got = ((Number) result).doubleValue();
                close(got, a[4], rel, line);
            } catch (InvocationTargetException e) {
                if (!error || !(e.getCause() instanceof HelmholtzException h)
                    || h.kind() != HelmholtzException.Kind.INVALID_INPUT || !h.field().equals("t")) throw e;
            }
            checked++;
        }
        return checked;
    }
    /** Run reference and invalid-input replays. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        int checked = 0;
        for (boolean single : new boolean[]{false, true}) {
            checked += transport(false, single) + transport(true, single) + melting(single);
        }
        try { Helmholtz.meltingRange(-1); throw new AssertionError("Expected invalid ice"); }
        catch (HelmholtzException e) { if (!e.field().equals("ice")) throw e; }
        try { Helmholtz.meltingRange(-1, 0f); throw new AssertionError("Expected invalid ice"); }
        catch (HelmholtzException e) { if (!e.field().equals("ice")) throw e; }
        System.out.println("Java water: " + checked + " reference rows and invalid inputs passed");
    }
}
