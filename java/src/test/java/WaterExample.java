import com.ricemath.helmholtz.Helmholtz;
import java.util.Locale;

/** Ordinary-water calls in mass SI units. */
public final class WaterExample {
    private WaterExample() { }
    /** Print results. @param args unused */
    public static void main(String[] args) {
        System.out.printf(Locale.ROOT, "viscosity = %.12g Pa s%n", Helmholtz.waterViscosity(298.15, 998.0));
        System.out.printf(Locale.ROOT, "enhanced viscosity = %.12g Pa s%n", Helmholtz.waterViscosityEnhanced(298.15, 998.0, 0.0, 0.0));
        System.out.printf(Locale.ROOT, "conductivity = %.12g W/(m K)%n", Helmholtz.waterConductivity(298.15, 998.0));
        var critical = new Helmholtz.WaterConductivityCritical(4200, 4000, .001, 0, 0);
        System.out.printf(Locale.ROOT, "enhanced conductivity = %.12g W/(m K)%n", Helmholtz.waterConductivityEnhanced(298.15, 998.0, critical));
        System.out.printf(Locale.ROOT, "melting pressure = %.12g Pa%n", Helmholtz.meltingPressure(0, 260.0));
        var range = Helmholtz.meltingRange(0);
        System.out.printf(Locale.ROOT, "melting range = %.12g to %.12g K%n", range.lo(), range.hi());
        System.out.printf(Locale.ROOT, "sublimation pressure = %.12g Pa%n", Helmholtz.sublimationPressure(230.0));
    }
}
