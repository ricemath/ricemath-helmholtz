import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.Measured;
import com.ricemath.helmholtz.Uncertain;
import java.util.Locale;

/** The same calculation with plain numbers and with a measured input. */
public final class UncertainExample {
    private UncertainExample() { }
    /** Print results. @param args unused */
    public static void main(String[] args) {
        double plain = Helmholtz.sublimationPressure(230.0);
        Uncertain measured = Helmholtz.sublimationPressure(new Measured(230.0, 0.5));
        System.out.printf(Locale.ROOT, "plain = %.12g Pa%n", plain);
        System.out.printf(Locale.ROOT, "measured = %.12g Pa +- %.6g Pa%n", measured.value(), measured.stdDev());
        System.out.println("same value = " + (Double.doubleToLongBits(plain) == Double.doubleToLongBits(measured.value())));
    }
}
