import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.HelmholtzException;

/** Complete user-page example. */
public final class Example {
    private Example() { }
    /** Run the example. @param args unused */
    public static void main(String[] args) {
        var ideal = new Helmholtz.Ideal(0, 0, 1,
            new Helmholtz.IdealPower[0], new Helmholtz.PlanckEinstein[0]);
        System.out.println("reduced energy = " + Helmholtz.alpha0(ideal, 1.0, 1.0).a());
        try {
            Helmholtz.alpha0(ideal, 0.0, 1.0);
        } catch (HelmholtzException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
