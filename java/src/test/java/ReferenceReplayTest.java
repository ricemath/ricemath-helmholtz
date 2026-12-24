import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.Helmholtz.AncillaryTerm;
import com.ricemath.helmholtz.HelmholtzException;
import com.ricemath.helmholtz.Measured;
import com.ricemath.helmholtz.Uncertain;
import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/uncertain_reference.tsv rows anc and wat, and checks the plain calls compile without casts. */
public final class ReferenceReplayTest {
    private ReferenceReplayTest() { }
    private static final AncillaryTerm[] TERMS = {
        new AncillaryTerm(-4.0, 1.5), new AncillaryTerm(1.25, 2.5), new AncillaryTerm(0.75, 1.75)};
    private static final double TC = 250.0;
    private static final double XC = 2.0e6;
    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.abs(b);
    }
    private static double plain(String[] f, double t) {
        return switch (f[1]) {
            case "ancillary_pressure" -> Helmholtz.ancillaryPressure(TERMS, TC, XC, t);
            case "ancillary_pressure_dt" -> Helmholtz.ancillaryPressureDt(TERMS, TC, XC, t);
            case "ancillary_liquid_density" -> Helmholtz.ancillaryLiquidDensity(TERMS, TC, XC, t);
            case "ancillary_liquid_density_dt" -> Helmholtz.ancillaryLiquidDensityDt(TERMS, TC, XC, t);
            case "ancillary_vapor_density" -> Helmholtz.ancillaryVaporDensity(TERMS, TC, XC, t);
            case "ancillary_vapor_density_dt" -> Helmholtz.ancillaryVaporDensityDt(TERMS, TC, XC, t);
            case "surface_tension" -> Helmholtz.surfaceTension(TERMS, TC, t);
            case "surface_tension_dt" -> Helmholtz.surfaceTensionDt(TERMS, TC, t);
            case "sublimation_pressure" -> Helmholtz.sublimationPressure(t);
            default -> Helmholtz.meltingPressure(ice(f[1]), t);
        };
    }
    private static Uncertain measured(String[] f, Measured t) {
        return switch (f[1]) {
            case "ancillary_pressure" -> Helmholtz.ancillaryPressure(TERMS, TC, XC, t);
            case "ancillary_pressure_dt" -> Helmholtz.ancillaryPressureDt(TERMS, TC, XC, t);
            case "ancillary_liquid_density" -> Helmholtz.ancillaryLiquidDensity(TERMS, TC, XC, t);
            case "ancillary_liquid_density_dt" -> Helmholtz.ancillaryLiquidDensityDt(TERMS, TC, XC, t);
            case "ancillary_vapor_density" -> Helmholtz.ancillaryVaporDensity(TERMS, TC, XC, t);
            case "ancillary_vapor_density_dt" -> Helmholtz.ancillaryVaporDensityDt(TERMS, TC, XC, t);
            case "surface_tension" -> Helmholtz.surfaceTension(TERMS, TC, t);
            case "surface_tension_dt" -> Helmholtz.surfaceTensionDt(TERMS, TC, t);
            case "sublimation_pressure" -> Helmholtz.sublimationPressure(t);
            default -> Helmholtz.meltingPressure(ice(f[1]), t);
        };
    }
    private static int ice(String name) {
        return switch (name.substring("melting_pressure_".length())) {
            case "Ih" -> 0;
            case "III" -> 1;
            case "V" -> 2;
            case "VI" -> 3;
            default -> 4;
        };
    }
    /** Run the checks. @param args path of the reference table */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            String[] f = line.split("\t");
            if (!f[0].equals("anc") && !f[0].equals("wat")) continue;
            double t = Double.parseDouble(f[2]);
            double u = Double.parseDouble(f[3]);
            double grad = Double.parseDouble(f[4]);
            double sd = Double.parseDouble(f[5]);
            Uncertain r = measured(f, new Measured(t, u));
            check(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(plain(f, t)), line + " value bits");
            check(close(r.stdDev(), sd), line + " stdDev " + r.stdDev());
            check(close(r.gradient()[0], grad), line + " gradient " + r.gradient()[0]);
            rows++;
        }
        check(rows == 84, "rows replayed: " + rows);
        // Plain double and float calls need no cast, and the return types are double and float.
        double d = Helmholtz.sublimationPressure(250.0);
        float s = Helmholtz.sublimationPressure(250.0f);
        double dm = Helmholtz.meltingPressure(0, 260.0);
        float sm = Helmholtz.meltingPressure(0, 260.0f);
        double dv = Helmholtz.waterViscosity(300.0, 900.0);
        float sv = Helmholtz.waterViscosity(300.0f, 900.0f);
        check(d > 0 && s > 0 && dm < 0 && sm < 0 && dv > 0 && sv > 0, "plain calls");
        check(Math.abs(s - d) <= 1e-5 * d, "float close to double");
        // Plain errors keep their kind and are not uncertainty errors.
        try {
            Helmholtz.sublimationPressure(10.0);
            throw new AssertionError("accepted out-of-range t");
        } catch (HelmholtzException e) {
            check(e.kind() == HelmholtzException.Kind.INVALID_INPUT && !e.reason().isEmpty(), "plain error kind");
        }
    }
}
