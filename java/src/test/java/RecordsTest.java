import com.ricemath.helmholtz.HelmholtzException;
import com.ricemath.helmholtz.Measured;
import com.ricemath.helmholtz.Uncertain;
import java.util.List;

/** Measured inputs and uncertain result records. */
public final class RecordsTest {
    private RecordsTest() { }
    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
    /** Run the checks. @param args unused */
    public static void main(String[] args) {
        // Measured inputs preserve their values.
        var m = new Measured(2.5, 0.1);
        check(m.value() == 2.5 && m.stdDev() == 0.1, "preserve");
        check(Measured.exact(3.0).stdDev() == 0.0 && Measured.exact(3.0).value() == 3.0, "exact");
        // Invalid standard deviations are rejected.
        for (double bad : new double[]{-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (HelmholtzException e) {
                check(e.kind() == HelmholtzException.Kind.BAD_STD_DEV
                    && e.field().equals("std_dev"), "bad std_dev error");
            }
        }
        // Available results expose warnings.
        var ok = Uncertain.available("rho", 1.5, 0.2, new double[]{0.5, 0.25}, List.of("near_limit: t"));
        check(ok.isAvailable() && ok.value() == 1.5 && ok.stdDev() == 0.2, "fields");
        check(ok.gradient().length == 2 && ok.gradient()[1] == 0.25, "gradient");
        check(ok.warnings().equals(List.of("near_limit: t")), "warnings");
        check(ok.toString().contains("near_limit") && ok.toString().contains("t"), "toString");
        // Unavailable outputs retain their reason.
        var gone = Uncertain.unavailable("cp", "jump");
        check(!gone.isAvailable(), "unavailable");
        try {
            gone.value();
            throw new AssertionError("read unavailable");
        } catch (HelmholtzException e) {
            check(e.kind() == HelmholtzException.Kind.UNAVAILABLE && e.field().equals("cp")
                && e.reason().equals("jump"), "unavailable error");
        }
        // The native kind codes keep their order.
        check(HelmholtzException.Kind.BAD_STD_DEV.ordinal() == 7
            && HelmholtzException.Kind.UNAVAILABLE.ordinal() == 9, "kind codes");
    }
}
