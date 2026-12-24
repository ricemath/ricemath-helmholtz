import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.Helmholtz.AncillaryTerm;
import com.ricemath.helmholtz.HelmholtzException;
import com.ricemath.helmholtz.Measured;
import com.ricemath.helmholtz.Uncertain;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Measured overloads and array-based Propagate methods. */
public final class PropagationTest {
    private PropagationTest() { }
    private static final AncillaryTerm[] TERMS = {
        new AncillaryTerm(-4.0, 1.5), new AncillaryTerm(1.25, 2.5), new AncillaryTerm(0.75, 1.75)};
    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
    private static void bits(double plain, Uncertain u, String what) {
        check(Double.doubleToLongBits(plain) == Double.doubleToLongBits(u.value()), what + " value bits");
        check(u.stdDev() == 0.0, what + " exact std_dev");
    }
    private static Measured m(double v, double u) { return new Measured(v, u); }
    /** Run the checks. @param args unused */
    public static void main(String[] args) {
        AtomicInteger warnings = new AtomicInteger();
        java.util.logging.Logger.getLogger("com.ricemath.helmholtz").addHandler(new Handler() {
            @Override public void publish(LogRecord r) { if (r.getLevel() == Level.WARNING) warnings.incrementAndGet(); }
            @Override public void flush() { }
            @Override public void close() { }
        });
        // Scenario: Every scoped method accepts measured inputs.
        Measured t = Measured.exact(400.0);
        bits(Helmholtz.ancillaryPressure(TERMS, 600.0, 2e7, 400.0), Helmholtz.ancillaryPressure(TERMS, 600, 2e7, t), "ap");
        bits(Helmholtz.ancillaryPressureDt(TERMS, 600.0, 2e7, 400.0), Helmholtz.ancillaryPressureDt(TERMS, 600, 2e7, t), "apdt");
        bits(Helmholtz.ancillaryLiquidDensity(TERMS, 600.0, 300, 400.0), Helmholtz.ancillaryLiquidDensity(TERMS, 600, 300, t), "ald");
        bits(Helmholtz.ancillaryLiquidDensityDt(TERMS, 600.0, 300, 400.0), Helmholtz.ancillaryLiquidDensityDt(TERMS, 600, 300, t), "aldt");
        bits(Helmholtz.ancillaryVaporDensity(TERMS, 600.0, 300, 400.0), Helmholtz.ancillaryVaporDensity(TERMS, 600, 300, t), "avd");
        bits(Helmholtz.ancillaryVaporDensityDt(TERMS, 600.0, 300, 400.0), Helmholtz.ancillaryVaporDensityDt(TERMS, 600, 300, t), "avdt");
        bits(Helmholtz.surfaceTension(TERMS, 600.0, 400.0), Helmholtz.surfaceTension(TERMS, 600, t), "st");
        bits(Helmholtz.surfaceTensionDt(TERMS, 600.0, 400.0), Helmholtz.surfaceTensionDt(TERMS, 600, t), "stdt");
        Measured w = Measured.exact(300.0);
        Measured rho = Measured.exact(900.0);
        bits(Helmholtz.waterViscosity(300.0, 900.0), Helmholtz.waterViscosity(w, rho), "wv");
        bits(Helmholtz.waterConductivity(300.0, 900.0), Helmholtz.waterConductivity(w, rho), "wc");
        Measured dp = Measured.exact(1e-7);
        Measured dpRef = Measured.exact(1e-7);
        bits(Helmholtz.waterViscosityEnhanced(300.0, 900.0, 1e-7, 1e-7),
            Helmholtz.waterViscosityEnhanced(w, rho, dp, dpRef), "wve");
        bits(Helmholtz.waterConductivityEnhanced(300.0, 900.0, new Helmholtz.WaterConductivityCritical(4200, 4000, 1e-3, 1e-7, 1e-7)),
            Helmholtz.waterConductivityEnhanced(w, rho, Measured.exact(4200), Measured.exact(4000), Measured.exact(1e-3), dp, dpRef), "wce");
        bits(Helmholtz.meltingPressure(0, 260.0), Helmholtz.meltingPressure(0, Measured.exact(260.0)), "mp");
        bits(Helmholtz.sublimationPressure(250.0), Helmholtz.sublimationPressure(Measured.exact(250.0)), "sp");
        // Scenario: Correlations determine propagated variance.
        double[] value = {300.0, 900.0};
        double[] sd = {1.0, 5.0};
        double r = 0.6;
        Uncertain c = Helmholtz.waterViscosityPropagate(value, sd, new double[][]{{1, r}, {r, 1}});
        double[] g = c.gradient();
        double variance = g[0] * g[0] * 1 + g[1] * g[1] * 25 + 2 * g[0] * g[1] * 5 * r;
        check(Math.abs(c.stdDev() * c.stdDev() - variance) <= 1e-9 * variance, "variance with correlation");
        Uncertain id = Helmholtz.waterViscosity(m(300, 1), m(900, 5));
        double[] gi = id.gradient();
        double vi = gi[0] * gi[0] + gi[1] * gi[1] * 25;
        check(Math.abs(id.stdDev() * id.stdDev() - vi) <= 1e-9 * vi, "identity variance");
        check(Helmholtz.waterViscosityPropagate(value, sd, null).stdDev() == id.stdDev(), "null is identity");
        // Scenario: Exact inputs and temperature differences retain their units.
        Uncertain mixed = Helmholtz.waterViscosity(m(300, 0), m(900, 5));
        check(Math.abs(mixed.stdDev() - Math.abs(mixed.gradient()[1]) * 5) <= 1e-12 * mixed.stdDev(), "exact input adds no variance");
        double dT = Helmholtz.sublimationPressure(m(250, 1)).stdDev();
        double slope = (Helmholtz.sublimationPressure(250.001) - Helmholtz.sublimationPressure(249.999)) / 0.002;
        check(Math.abs(dT - Math.abs(slope)) <= 1e-3 * dT, "temperature std_dev in kelvin");
        // Scenario: Input limits produce a visible warning.
        Uncertain near = Helmholtz.sublimationPressure(m(50.5, 1.0));
        check(near.warnings().size() == 1 && near.warnings().get(0).contains("near_limit")
            && near.warnings().get(0).contains("t") && near.toString().contains("near_limit"), "near_limit warning");
        check(warnings.get() == 1, "one logger warning, got " + warnings.get());
        // Scenario: Native errors preserve their context.
        try {
            Helmholtz.sublimationPressure(m(10.0, 1.0));
            throw new AssertionError("accepted out-of-range t");
        } catch (HelmholtzException e) {
            check(e.kind() == HelmholtzException.Kind.INVALID_INPUT && !e.reason().isEmpty(), "range error");
        }
        try {
            Helmholtz.waterViscosityPropagate(value, sd, new double[][]{{1, 2}, {2, 1}});
            throw new AssertionError("accepted bad correlation");
        } catch (HelmholtzException e) {
            check(e.kind() == HelmholtzException.Kind.BAD_CORRELATION, "bad correlation kind");
        }
        // Scenario: Corners preserve the full maximizing gradient (melting curve change near 251.165 K).
        Uncertain corner = Helmholtz.meltingPressure(1, m(251.2, 0.5));
        check(corner.warnings().size() >= 1 && corner.stdDev() > 0.0, "corner is near_limit");
        // Scenario: Propagation respects execution guardrails (no logfile, no board read; time is bounded by the gate).
        check(Helmholtz.waterConductivityEnhancedPropagate(new double[]{300, 900, 4200, 4000, 1e-3, 1e-7, 1e-7},
            new double[7], null).stdDev() == 0.0, "all exact gives zero std_dev");
    }
}
