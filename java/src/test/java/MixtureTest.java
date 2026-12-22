import com.ricemath.helmholtz.Helmholtz;
import java.lang.reflect.Array;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Both-precision mixture and derivative-slice replay against C calls. */
public final class MixtureTest {
    private MixtureTest() { }
    private static Object adapt(Object value, Class<?> type) throws Exception {
        if (type == float.class) return ((Number) value).floatValue();
        if (type.isArray()) {
            int n = Array.getLength(value);
            Object a = Array.newInstance(type.componentType(), n);
            for (int i = 0; i < n; i++) Array.set(a, i, adapt(Array.get(value, i), type.componentType()));
            return a;
        }
        if (type.isRecord()) {
            RecordComponent[] source = value.getClass().getRecordComponents();
            RecordComponent[] fields = type.getRecordComponents();
            Class<?>[] types = Arrays.stream(fields).map(RecordComponent::getType).toArray(Class<?>[]::new);
            Object[] args = new Object[types.length];
            for (int i = 0; i < types.length; i++) args[i] = adapt(source[i].getAccessor().invoke(value), types[i]);
            return type.getDeclaredConstructor(types).newInstance(args);
        }
        return value;
    }
    private static void flatten(Object value, List<Double> result) throws Exception {
        if (value instanceof Number n) result.add(n.doubleValue());
        else if (value.getClass().isArray()) for (int i = 0; i < Array.getLength(value); i++) flatten(Array.get(value, i), result);
        else for (RecordComponent f : value.getClass().getRecordComponents()) flatten(f.getAccessor().invoke(value), result);
    }
    /** Run each mixture export against C. @param args native reference streams @throws Exception on mismatch */
    public static void main(String[] args) throws Exception {
        var pure = new Helmholtz.PureCritical[]{new Helmholtz.PureCritical(200, 8000), new Helmholtz.PureCritical(300, 5000)};
        var power = new Helmholtz.PowerTerm[]{new Helmholtz.PowerTerm(-0.5, 1, 1.25, 0, 0)};
        var ideal = new Helmholtz.Ideal(1, -2, 2.5, new Helmholtz.IdealPower[0], new Helmholtz.PlanckEinstein[0]);
        var residual = new Helmholtz.Residual(power, new Helmholtz.GaussTerm[0], new Helmholtz.NonanalyticTerm[0]);
        var components = new Helmholtz.Component[]{new Helmholtz.Component(pure[0], ideal, residual), new Helmholtz.Component(pure[1], ideal, residual)};
        var pairs = new Helmholtz.DeparturePair[]{new Helmholtz.DeparturePair(0.75, power,
            new Helmholtz.GergTerm[]{new Helmholtz.GergTerm(0.25, 2, 0.5, 1, 0.5, 0.5, 0.5)})};
        for (int precision = 0; precision < 2; precision++) {
            final boolean f32 = precision == 1;
            List<String> lines = Files.readAllLines(Path.of(args[precision]));
            if (lines.size() != 5) throw new AssertionError("Incomplete C mixture stream");
            for (String line : lines) {
                String[] words = line.split(" ");
                String name = words[0];
                double[] x = {0.25, 0.75};
                double[] a = {Double.NaN, Double.NaN}, b = a.clone();
                Object[] inputs = switch (name) {
                    case "reducingGerg" -> new Object[]{x, pure, new Helmholtz.GergPair[]{new Helmholtz.GergPair(1.25, 0.875, 0.75, 1.125)}, a, b};
                    case "reducingLj" -> new Object[]{x, pure, new Helmholtz.LjPair[]{new Helmholtz.LjPair(-12.5, 0.000015)}, a, b};
                    case "departure" -> new Object[]{x, pairs, 0.5, 1.25, a};
                    case "mixtureAlpha" -> new Object[]{x, components, new Helmholtz.Reducing(275, 5500), 0.5, 1.25, a, b};
                    case "mixtureAlphaDeparture" -> new Object[]{x, components, new Helmholtz.Reducing(275, 5500), 0.5, 1.25, a, b, pairs};
                    default -> throw new AssertionError(name);
                };
                Method method = Arrays.stream(Helmholtz.class.getMethods()).filter(m -> m.getName().equals(name)
                    && m.getParameterTypes()[0] == (f32 ? float[].class : double[].class)).findFirst().orElseThrow();
                Class<?>[] types = method.getParameterTypes();
                for (int i = 0; i < inputs.length; i++) inputs[i] = adapt(inputs[i], types[i]);
                List<Double> actual = new ArrayList<>();
                flatten(method.invoke(null, inputs), actual);
                int start = name.startsWith("reducing") ? 3 : name.equals("departure") ? 4 : 5;
                flatten(inputs[start], actual);
                if (!name.equals("departure")) flatten(inputs[start + 1], actual);
                if (actual.size() != words.length - 1) throw new AssertionError("Shape " + name);
                for (int i = 0; i < actual.size(); i++) if (Double.doubleToLongBits(actual.get(i))
                    != Double.doubleToLongBits(Double.parseDouble(words[i + 1]))) throw new AssertionError(name + " result " + i);
                List<Double> original = new ArrayList<>();
                flatten(inputs[0], original);
                if (!original.equals(List.of(0.25, 0.75))) throw new AssertionError("Composition changed");
            }
        }
        System.out.println("Java mixtures: 10 calls and derivative slices match C bits");
    }
}
