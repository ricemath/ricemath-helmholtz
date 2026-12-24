import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.HelmholtzException;
import java.lang.reflect.Array;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.Executors;

/** Replay the independent native fixture stream through the public Java methods. */
public final class ReplayTest {
    private ReplayTest() { }
    private static final String[] NAMES = ("alpha0 alphar powerTerms gaussTerms nonanalyticTerms "
        + "ancillaryPressure ancillaryLiquidDensity ancillaryVaporDensity state densityPt flashPt saturationT "
        + "saturationP virialB virialC boyleTemperature surfaceTension surfaceTensionDt ancillaryPressureDt "
        + "ancillaryLiquidDensityDt ancillaryVaporDensityDt sinhCoshTerms doubleExpTerms spinodalDensities "
        + "ancillaryTemperature saturationPFromAncillary stateDerived vaporization saturationSlopes flashPh "
        + "flashPs flashTq flashPq flashTrho virialBDt jouleThomsonZeroDensity jouleThomsonInversionZeroDensity").split(" ");
    private static final class Cursor {
        final double[] values;
        int index;
        Cursor(String text) {
            values = text.equals("-") ? new double[0] : Arrays.stream(text.split(","))
                .mapToDouble(s -> Double.longBitsToDouble(Long.parseUnsignedLong(s, 16))).toArray();
        }
        double next() { return values[index++]; }
        Object scalar(Class<?> type) {
            double v = next();
            if (type == int.class) return (int) v;
            if (type == float.class) return (float) v;
            return v;
        }
        Object terms(Class<?> array, int count) throws Exception {
            Object result = Array.newInstance(array.componentType(), count);
            for (int i = 0; i < count; i++) Array.set(result, i, model(array.componentType()));
            return result;
        }
        Object model(Class<?> type) throws Exception {
            RecordComponent[] fields = type.getRecordComponents();
            Object[] args = new Object[fields.length];
            Class<?>[] types = Arrays.stream(fields).map(RecordComponent::getType).toArray(Class<?>[]::new);
            int firstArray = -1;
            for (int i = 0; i < types.length; i++) if (types[i].isArray()) { firstArray = i; break; }
            int[] counts = new int[types.length];
            for (int i = 0; i < types.length; i++) {
                if (i == firstArray) for (int k = i; k < types.length; k++) counts[k] = (int) next();
                args[i] = types[i].isArray() ? terms(types[i], counts[i])
                    : types[i].isRecord() ? model(types[i]) : scalar(types[i]);
            }
            return type.getDeclaredConstructor(types).newInstance(args);
        }
    }
    private static boolean singlePrecision(Method m) {
        return Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t.getTypeName().contains("F32"));
    }
    private static Object[] inputs(int k, Method method, Cursor c) throws Exception {
        Class<?>[] types = method.getParameterTypes();
        Object[] args = new Object[types.length];
        if (k == 21) {
            Object tau = c.scalar(types[2]);
            args[0] = c.terms(types[0], (int) c.next());
            args[1] = c.terms(types[1], (c.values.length - c.index) / 2);
            args[2] = tau;
        } else if (types[0].isArray()) {
            for (int i = 1; i < types.length; i++) args[i] = c.scalar(types[i]);
            int width = types[0].componentType().getRecordComponents().length;
            args[0] = c.terms(types[0], (c.values.length - c.index) / width);
        } else {
            args[0] = c.model(types[0]);
            if (k == 25) {
                Object min = c.scalar(types[4]);
                Object pressure = c.scalar(types[5]);
                args[1] = c.terms(types[1], (int) c.next());
                args[2] = c.terms(types[2], (int) c.next());
                args[3] = c.terms(types[3], (c.values.length - c.index) / 2);
                args[4] = min;
                args[5] = pressure;
            } else for (int i = 1; i < args.length; i++) args[i] = c.scalar(types[i]);
        }
        if (c.index != c.values.length) throw new AssertionError("Unconsumed fixture input");
        return args;
    }
    private static void flatten(Object value, List<Double> out) throws Exception {
        if (value instanceof Number n) out.add(n.doubleValue());
        else for (RecordComponent field : value.getClass().getRecordComponents())
            flatten(field.getAccessor().invoke(value), out);
    }
    private static void replay(String line) throws Exception {
        String[] row = line.split("\t", -1);
        int k = Integer.parseInt(row[2]);
        boolean f32 = row[1].equals("24");
        Method method = Arrays.stream(Helmholtz.class.getMethods())
            .filter(m -> m.getReturnType() != com.ricemath.helmholtz.Uncertain.class && m.getName().equals(NAMES[k]) && singlePrecision(m) == f32).findFirst().orElseThrow();
        Object[] args = inputs(k, method, new Cursor(row[4]));
        int code = Integer.parseInt(row[6]);
        try {
            Object result = method.invoke(null, args);
            if (code != 0) throw new AssertionError("Expected native rejection: " + line);
            List<Double> actual = new ArrayList<>();
            if (k == 33) {
                Method phase = result.getClass().getMethod("phase");
                int p = (Integer) phase.invoke(result);
                actual.add((double) p);
                if (p != 0) flatten(result.getClass().getMethod("quality").invoke(result), actual);
                flatten(result.getClass().getMethod(p == 0 ? "state" : "flash").invoke(result), actual);
            } else flatten(result, actual);
            Cursor expected = new Cursor(row[5]);
            if (actual.size() != expected.values.length) throw new AssertionError("Result shape: " + line);
            for (double value : actual) {
                double want = expected.next();
                if (Double.doubleToLongBits(value) != Double.doubleToLongBits(want))
                    throw new AssertionError(method.getName() + " got " + value + " expected " + want + ": " + row[3]);
            }
        } catch (InvocationTargetException e) {
            if (!(e.getCause() instanceof HelmholtzException fault)) throw e;
            String field = fault.field().isEmpty() ? "-" : fault.field();
            if (code == 0 || fault.kind().ordinal() != (code & 255) || !field.equals(row[7]))
                throw new AssertionError("Wrong native error: " + line, fault);
            if (!fault.getMessage().contains(fault.kind().name())) throw new AssertionError("Missing error kind");
        }
    }
    /** Run all fixture rows, then concurrent calls. @param args stream file @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        int count = 0;
        boolean[][] seen = new boolean[2][NAMES.length];
        for (String line : lines) {
            if (line.startsWith("END ")) {
                if (Integer.parseInt(line.substring(4)) != count) throw new AssertionError("END count");
            } else {
                replay(line);
                String[] r = line.split("\t");
                seen[r[1].equals("24") ? 1 : 0][Integer.parseInt(r[2])] = true;
                count++;
            }
        }
        if (lines.isEmpty() || !lines.getLast().equals("END " + count)) throw new AssertionError("Missing END");
        for (boolean[] precision : seen) for (boolean present : precision)
            if (!present) throw new AssertionError("Missing function or precision");
        List<String> samples = lines.stream().filter(s -> s.startsWith("R\t") && s.split("\t")[6].equals("0"))
            .limit(16).toList();
        try (var pool = Executors.newFixedThreadPool(4)) {
            var jobs = new ArrayList<java.util.concurrent.Callable<Void>>();
            for (int thread = 0; thread < 4; thread++) jobs.add(() -> {
                for (String sample : samples) replay(sample);
                return null;
            });
            for (var future : pool.invokeAll(jobs)) future.get();
        }
        System.out.println("Java replay: " + count + " fixture rows with equal bits; four threads passed");
    }
}
