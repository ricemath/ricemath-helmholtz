// Written from capi/include/ricemath_helmholtz.h.
#nullable enable
namespace RiceMath.Helmholtz;

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawIdealPower
{
    public double n;
    public double t;
}

/// <summary>Values of the C struct rm_helmholtz_ideal_power.</summary>
public readonly unsafe partial record struct IdealPower(double N, double T)
{
    internal RawIdealPower ToRaw(Pins pins) => new RawIdealPower
    {
        n = N,
        t = T,
    };

    internal static unsafe RawIdealPower* PinSpan(System.ReadOnlySpan<IdealPower> items, Pins pins)
    {
        var raw = new RawIdealPower[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawIdealPower* PinOrNull(IdealPower[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static IdealPower FromRaw(in RawIdealPower r) => new IdealPower(r.n, r.t);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawIdealPowerF32
{
    public float n;
    public float t;
}

/// <summary>Values of the C struct rm_helmholtz_ideal_power_f32.</summary>
public readonly unsafe partial record struct IdealPowerF32(float N, float T)
{
    internal RawIdealPowerF32 ToRaw(Pins pins) => new RawIdealPowerF32
    {
        n = N,
        t = T,
    };

    internal static unsafe RawIdealPowerF32* PinSpan(System.ReadOnlySpan<IdealPowerF32> items, Pins pins)
    {
        var raw = new RawIdealPowerF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawIdealPowerF32* PinOrNull(IdealPowerF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static IdealPowerF32 FromRaw(in RawIdealPowerF32 r) => new IdealPowerF32(r.n, r.t);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPlanckEinstein
{
    public double v;
    public double theta;
}

/// <summary>Values of the C struct rm_helmholtz_planck_einstein.</summary>
public readonly unsafe partial record struct PlanckEinstein(double V, double Theta)
{
    internal RawPlanckEinstein ToRaw(Pins pins) => new RawPlanckEinstein
    {
        v = V,
        theta = Theta,
    };

    internal static unsafe RawPlanckEinstein* PinSpan(System.ReadOnlySpan<PlanckEinstein> items, Pins pins)
    {
        var raw = new RawPlanckEinstein[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPlanckEinstein* PinOrNull(PlanckEinstein[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PlanckEinstein FromRaw(in RawPlanckEinstein r) => new PlanckEinstein(r.v, r.theta);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPlanckEinsteinF32
{
    public float v;
    public float theta;
}

/// <summary>Values of the C struct rm_helmholtz_planck_einstein_f32.</summary>
public readonly unsafe partial record struct PlanckEinsteinF32(float V, float Theta)
{
    internal RawPlanckEinsteinF32 ToRaw(Pins pins) => new RawPlanckEinsteinF32
    {
        v = V,
        theta = Theta,
    };

    internal static unsafe RawPlanckEinsteinF32* PinSpan(System.ReadOnlySpan<PlanckEinsteinF32> items, Pins pins)
    {
        var raw = new RawPlanckEinsteinF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPlanckEinsteinF32* PinOrNull(PlanckEinsteinF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PlanckEinsteinF32 FromRaw(in RawPlanckEinsteinF32 r) => new PlanckEinsteinF32(r.v, r.theta);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPowerTerm
{
    public double n;
    public uint d;
    public double t;
    public uint l;
    public double gamma;
}

/// <summary>Values of the C struct rm_helmholtz_power_term.</summary>
public readonly unsafe partial record struct PowerTerm(double N, uint D, double T, uint L, double Gamma)
{
    internal RawPowerTerm ToRaw(Pins pins) => new RawPowerTerm
    {
        n = N,
        d = D,
        t = T,
        l = L,
        gamma = Gamma,
    };

    internal static unsafe RawPowerTerm* PinSpan(System.ReadOnlySpan<PowerTerm> items, Pins pins)
    {
        var raw = new RawPowerTerm[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPowerTerm* PinOrNull(PowerTerm[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PowerTerm FromRaw(in RawPowerTerm r) => new PowerTerm(r.n, r.d, r.t, r.l, r.gamma);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPowerTermF32
{
    public float n;
    public uint d;
    public float t;
    public uint l;
    public float gamma;
}

/// <summary>Values of the C struct rm_helmholtz_power_term_f32.</summary>
public readonly unsafe partial record struct PowerTermF32(float N, uint D, float T, uint L, float Gamma)
{
    internal RawPowerTermF32 ToRaw(Pins pins) => new RawPowerTermF32
    {
        n = N,
        d = D,
        t = T,
        l = L,
        gamma = Gamma,
    };

    internal static unsafe RawPowerTermF32* PinSpan(System.ReadOnlySpan<PowerTermF32> items, Pins pins)
    {
        var raw = new RawPowerTermF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPowerTermF32* PinOrNull(PowerTermF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PowerTermF32 FromRaw(in RawPowerTermF32 r) => new PowerTermF32(r.n, r.d, r.t, r.l, r.gamma);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawGaussTerm
{
    public double n;
    public uint d;
    public double t;
    public double eta;
    public double beta;
    public double gamma;
    public double epsilon;
}

/// <summary>Values of the C struct rm_helmholtz_gauss_term.</summary>
public readonly unsafe partial record struct GaussTerm(double N, uint D, double T, double Eta, double Beta, double Gamma, double Epsilon)
{
    internal RawGaussTerm ToRaw(Pins pins) => new RawGaussTerm
    {
        n = N,
        d = D,
        t = T,
        eta = Eta,
        beta = Beta,
        gamma = Gamma,
        epsilon = Epsilon,
    };

    internal static unsafe RawGaussTerm* PinSpan(System.ReadOnlySpan<GaussTerm> items, Pins pins)
    {
        var raw = new RawGaussTerm[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawGaussTerm* PinOrNull(GaussTerm[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static GaussTerm FromRaw(in RawGaussTerm r) => new GaussTerm(r.n, r.d, r.t, r.eta, r.beta, r.gamma, r.epsilon);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawGaussTermF32
{
    public float n;
    public uint d;
    public float t;
    public float eta;
    public float beta;
    public float gamma;
    public float epsilon;
}

/// <summary>Values of the C struct rm_helmholtz_gauss_term_f32.</summary>
public readonly unsafe partial record struct GaussTermF32(float N, uint D, float T, float Eta, float Beta, float Gamma, float Epsilon)
{
    internal RawGaussTermF32 ToRaw(Pins pins) => new RawGaussTermF32
    {
        n = N,
        d = D,
        t = T,
        eta = Eta,
        beta = Beta,
        gamma = Gamma,
        epsilon = Epsilon,
    };

    internal static unsafe RawGaussTermF32* PinSpan(System.ReadOnlySpan<GaussTermF32> items, Pins pins)
    {
        var raw = new RawGaussTermF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawGaussTermF32* PinOrNull(GaussTermF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static GaussTermF32 FromRaw(in RawGaussTermF32 r) => new GaussTermF32(r.n, r.d, r.t, r.eta, r.beta, r.gamma, r.epsilon);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawNonanalyticTerm
{
    public double n;
    public double a;
    public double b;
    public double beta;
    public double big_a;
    public double big_b;
    public double big_c;
    public double big_d;
}

/// <summary>Values of the C struct rm_helmholtz_nonanalytic_term.</summary>
public readonly unsafe partial record struct NonanalyticTerm(double N, double A, double B, double Beta, double BigA, double BigB, double BigC, double BigD)
{
    internal RawNonanalyticTerm ToRaw(Pins pins) => new RawNonanalyticTerm
    {
        n = N,
        a = A,
        b = B,
        beta = Beta,
        big_a = BigA,
        big_b = BigB,
        big_c = BigC,
        big_d = BigD,
    };

    internal static unsafe RawNonanalyticTerm* PinSpan(System.ReadOnlySpan<NonanalyticTerm> items, Pins pins)
    {
        var raw = new RawNonanalyticTerm[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawNonanalyticTerm* PinOrNull(NonanalyticTerm[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static NonanalyticTerm FromRaw(in RawNonanalyticTerm r) => new NonanalyticTerm(r.n, r.a, r.b, r.beta, r.big_a, r.big_b, r.big_c, r.big_d);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawNonanalyticTermF32
{
    public float n;
    public float a;
    public float b;
    public float beta;
    public float big_a;
    public float big_b;
    public float big_c;
    public float big_d;
}

/// <summary>Values of the C struct rm_helmholtz_nonanalytic_term_f32.</summary>
public readonly unsafe partial record struct NonanalyticTermF32(float N, float A, float B, float Beta, float BigA, float BigB, float BigC, float BigD)
{
    internal RawNonanalyticTermF32 ToRaw(Pins pins) => new RawNonanalyticTermF32
    {
        n = N,
        a = A,
        b = B,
        beta = Beta,
        big_a = BigA,
        big_b = BigB,
        big_c = BigC,
        big_d = BigD,
    };

    internal static unsafe RawNonanalyticTermF32* PinSpan(System.ReadOnlySpan<NonanalyticTermF32> items, Pins pins)
    {
        var raw = new RawNonanalyticTermF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawNonanalyticTermF32* PinOrNull(NonanalyticTermF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static NonanalyticTermF32 FromRaw(in RawNonanalyticTermF32 r) => new NonanalyticTermF32(r.n, r.a, r.b, r.beta, r.big_a, r.big_b, r.big_c, r.big_d);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawIdeal
{
    public double a1;
    public double a2;
    public double c;
    public RawIdealPower* power;
    public nuint power_len;
    public RawPlanckEinstein* planck;
    public nuint planck_len;
}

/// <summary>Values of the C struct rm_helmholtz_ideal.</summary>
public readonly unsafe partial record struct Ideal(double A1, double A2, double C, IdealPower[] Power, PlanckEinstein[] Planck)
{
    internal RawIdeal ToRaw(Pins pins) => new RawIdeal
    {
        a1 = A1,
        a2 = A2,
        c = C,
        power = IdealPower.PinOrNull(Power, pins),
        power_len = (nuint)(Power?.Length ?? 0),
        planck = PlanckEinstein.PinOrNull(Planck, pins),
        planck_len = (nuint)(Planck?.Length ?? 0),
    };

    internal static unsafe RawIdeal* PinSpan(System.ReadOnlySpan<Ideal> items, Pins pins)
    {
        var raw = new RawIdeal[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawIdeal* PinOrNull(Ideal[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawIdealF32
{
    public float a1;
    public float a2;
    public float c;
    public RawIdealPowerF32* power;
    public nuint power_len;
    public RawPlanckEinsteinF32* planck;
    public nuint planck_len;
}

/// <summary>Values of the C struct rm_helmholtz_ideal_f32.</summary>
public readonly unsafe partial record struct IdealF32(float A1, float A2, float C, IdealPowerF32[] Power, PlanckEinsteinF32[] Planck)
{
    internal RawIdealF32 ToRaw(Pins pins) => new RawIdealF32
    {
        a1 = A1,
        a2 = A2,
        c = C,
        power = IdealPowerF32.PinOrNull(Power, pins),
        power_len = (nuint)(Power?.Length ?? 0),
        planck = PlanckEinsteinF32.PinOrNull(Planck, pins),
        planck_len = (nuint)(Planck?.Length ?? 0),
    };

    internal static unsafe RawIdealF32* PinSpan(System.ReadOnlySpan<IdealF32> items, Pins pins)
    {
        var raw = new RawIdealF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawIdealF32* PinOrNull(IdealF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawResidual
{
    public RawPowerTerm* power;
    public nuint power_len;
    public RawGaussTerm* gauss;
    public nuint gauss_len;
    public RawNonanalyticTerm* nonanalytic;
    public nuint nonanalytic_len;
}

/// <summary>Values of the C struct rm_helmholtz_residual.</summary>
public readonly unsafe partial record struct Residual(PowerTerm[] Power, GaussTerm[] Gauss, NonanalyticTerm[] Nonanalytic)
{
    internal RawResidual ToRaw(Pins pins) => new RawResidual
    {
        power = PowerTerm.PinOrNull(Power, pins),
        power_len = (nuint)(Power?.Length ?? 0),
        gauss = GaussTerm.PinOrNull(Gauss, pins),
        gauss_len = (nuint)(Gauss?.Length ?? 0),
        nonanalytic = NonanalyticTerm.PinOrNull(Nonanalytic, pins),
        nonanalytic_len = (nuint)(Nonanalytic?.Length ?? 0),
    };

    internal static unsafe RawResidual* PinSpan(System.ReadOnlySpan<Residual> items, Pins pins)
    {
        var raw = new RawResidual[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawResidual* PinOrNull(Residual[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawResidualF32
{
    public RawPowerTermF32* power;
    public nuint power_len;
    public RawGaussTermF32* gauss;
    public nuint gauss_len;
    public RawNonanalyticTermF32* nonanalytic;
    public nuint nonanalytic_len;
}

/// <summary>Values of the C struct rm_helmholtz_residual_f32.</summary>
public readonly unsafe partial record struct ResidualF32(PowerTermF32[] Power, GaussTermF32[] Gauss, NonanalyticTermF32[] Nonanalytic)
{
    internal RawResidualF32 ToRaw(Pins pins) => new RawResidualF32
    {
        power = PowerTermF32.PinOrNull(Power, pins),
        power_len = (nuint)(Power?.Length ?? 0),
        gauss = GaussTermF32.PinOrNull(Gauss, pins),
        gauss_len = (nuint)(Gauss?.Length ?? 0),
        nonanalytic = NonanalyticTermF32.PinOrNull(Nonanalytic, pins),
        nonanalytic_len = (nuint)(Nonanalytic?.Length ?? 0),
    };

    internal static unsafe RawResidualF32* PinSpan(System.ReadOnlySpan<ResidualF32> items, Pins pins)
    {
        var raw = new RawResidualF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawResidualF32* PinOrNull(ResidualF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDerivs
{
    public double a;
    public double a_d;
    public double a_t;
    public double a_dd;
    public double a_dt;
    public double a_tt;
}

/// <summary>Values of the C struct rm_helmholtz_derivs.</summary>
public readonly unsafe partial record struct Derivs(double A, double AD, double AT, double ADd, double ADt, double ATt)
{
    internal RawDerivs ToRaw(Pins pins) => new RawDerivs
    {
        a = A,
        a_d = AD,
        a_t = AT,
        a_dd = ADd,
        a_dt = ADt,
        a_tt = ATt,
    };

    internal static unsafe RawDerivs* PinSpan(System.ReadOnlySpan<Derivs> items, Pins pins)
    {
        var raw = new RawDerivs[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDerivs* PinOrNull(Derivs[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static Derivs FromRaw(in RawDerivs r) => new Derivs(r.a, r.a_d, r.a_t, r.a_dd, r.a_dt, r.a_tt);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDerivsF32
{
    public float a;
    public float a_d;
    public float a_t;
    public float a_dd;
    public float a_dt;
    public float a_tt;
}

/// <summary>Values of the C struct rm_helmholtz_derivs_f32.</summary>
public readonly unsafe partial record struct DerivsF32(float A, float AD, float AT, float ADd, float ADt, float ATt)
{
    internal RawDerivsF32 ToRaw(Pins pins) => new RawDerivsF32
    {
        a = A,
        a_d = AD,
        a_t = AT,
        a_dd = ADd,
        a_dt = ADt,
        a_tt = ATt,
    };

    internal static unsafe RawDerivsF32* PinSpan(System.ReadOnlySpan<DerivsF32> items, Pins pins)
    {
        var raw = new RawDerivsF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDerivsF32* PinOrNull(DerivsF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static DerivsF32 FromRaw(in RawDerivsF32 r) => new DerivsF32(r.a, r.a_d, r.a_t, r.a_dd, r.a_dt, r.a_tt);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawAncillaryTerm
{
    public double n;
    public double t;
}

/// <summary>Values of the C struct rm_helmholtz_ancillary_term.</summary>
public readonly unsafe partial record struct AncillaryTerm(double N, double T)
{
    internal RawAncillaryTerm ToRaw(Pins pins) => new RawAncillaryTerm
    {
        n = N,
        t = T,
    };

    internal static unsafe RawAncillaryTerm* PinSpan(System.ReadOnlySpan<AncillaryTerm> items, Pins pins)
    {
        var raw = new RawAncillaryTerm[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawAncillaryTerm* PinOrNull(AncillaryTerm[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static AncillaryTerm FromRaw(in RawAncillaryTerm r) => new AncillaryTerm(r.n, r.t);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawAncillaryTermF32
{
    public float n;
    public float t;
}

/// <summary>Values of the C struct rm_helmholtz_ancillary_term_f32.</summary>
public readonly unsafe partial record struct AncillaryTermF32(float N, float T)
{
    internal RawAncillaryTermF32 ToRaw(Pins pins) => new RawAncillaryTermF32
    {
        n = N,
        t = T,
    };

    internal static unsafe RawAncillaryTermF32* PinSpan(System.ReadOnlySpan<AncillaryTermF32> items, Pins pins)
    {
        var raw = new RawAncillaryTermF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawAncillaryTermF32* PinOrNull(AncillaryTermF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static AncillaryTermF32 FromRaw(in RawAncillaryTermF32 r) => new AncillaryTermF32(r.n, r.t);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawFluid
{
    public double t_red;
    public double rho_red;
    public double r;
    public double molar_mass;
    public double t_crit;
    public double p_crit;
    public double rho_crit;
    public double rho_max;
    public RawIdeal ideal;
    public RawResidual residual;
}

/// <summary>Values of the C struct rm_helmholtz_fluid.</summary>
public readonly unsafe partial record struct Fluid(double TRed, double RhoRed, double R, double MolarMass, double TCrit, double PCrit, double RhoCrit, double RhoMax, Ideal Ideal, Residual Residual)
{
    internal RawFluid ToRaw(Pins pins) => new RawFluid
    {
        t_red = TRed,
        rho_red = RhoRed,
        r = R,
        molar_mass = MolarMass,
        t_crit = TCrit,
        p_crit = PCrit,
        rho_crit = RhoCrit,
        rho_max = RhoMax,
        ideal = Ideal.ToRaw(pins),
        residual = Residual.ToRaw(pins),
    };

    internal static unsafe RawFluid* PinSpan(System.ReadOnlySpan<Fluid> items, Pins pins)
    {
        var raw = new RawFluid[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawFluid* PinOrNull(Fluid[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawFluidF32
{
    public float t_red;
    public float rho_red;
    public float r;
    public float molar_mass;
    public float t_crit;
    public float p_crit;
    public float rho_crit;
    public float rho_max;
    public RawIdealF32 ideal;
    public RawResidualF32 residual;
}

/// <summary>Values of the C struct rm_helmholtz_fluid_f32.</summary>
public readonly unsafe partial record struct FluidF32(float TRed, float RhoRed, float R, float MolarMass, float TCrit, float PCrit, float RhoCrit, float RhoMax, IdealF32 Ideal, ResidualF32 Residual)
{
    internal RawFluidF32 ToRaw(Pins pins) => new RawFluidF32
    {
        t_red = TRed,
        rho_red = RhoRed,
        r = R,
        molar_mass = MolarMass,
        t_crit = TCrit,
        p_crit = PCrit,
        rho_crit = RhoCrit,
        rho_max = RhoMax,
        ideal = Ideal.ToRaw(pins),
        residual = Residual.ToRaw(pins),
    };

    internal static unsafe RawFluidF32* PinSpan(System.ReadOnlySpan<FluidF32> items, Pins pins)
    {
        var raw = new RawFluidF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawFluidF32* PinOrNull(FluidF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawStateValues
{
    public double p;
    public double z;
    public double u;
    public double h;
    public double s;
    public double a;
    public double g;
    public double cv;
    public double cp;
    public double w;
    public double dp_drho;
    public double dp_dt;
    public double ln_phi;
}

/// <summary>Values of the C struct rm_helmholtz_state_values.</summary>
public readonly unsafe partial record struct StateValues(double P, double Z, double U, double H, double S, double A, double G, double Cv, double Cp, double W, double DpDrho, double DpDt, double LnPhi)
{
    internal RawStateValues ToRaw(Pins pins) => new RawStateValues
    {
        p = P,
        z = Z,
        u = U,
        h = H,
        s = S,
        a = A,
        g = G,
        cv = Cv,
        cp = Cp,
        w = W,
        dp_drho = DpDrho,
        dp_dt = DpDt,
        ln_phi = LnPhi,
    };

    internal static unsafe RawStateValues* PinSpan(System.ReadOnlySpan<StateValues> items, Pins pins)
    {
        var raw = new RawStateValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawStateValues* PinOrNull(StateValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static StateValues FromRaw(in RawStateValues r) => new StateValues(r.p, r.z, r.u, r.h, r.s, r.a, r.g, r.cv, r.cp, r.w, r.dp_drho, r.dp_dt, r.ln_phi);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawStateValuesF32
{
    public float p;
    public float z;
    public float u;
    public float h;
    public float s;
    public float a;
    public float g;
    public float cv;
    public float cp;
    public float w;
    public float dp_drho;
    public float dp_dt;
    public float ln_phi;
}

/// <summary>Values of the C struct rm_helmholtz_state_values_f32.</summary>
public readonly unsafe partial record struct StateValuesF32(float P, float Z, float U, float H, float S, float A, float G, float Cv, float Cp, float W, float DpDrho, float DpDt, float LnPhi)
{
    internal RawStateValuesF32 ToRaw(Pins pins) => new RawStateValuesF32
    {
        p = P,
        z = Z,
        u = U,
        h = H,
        s = S,
        a = A,
        g = G,
        cv = Cv,
        cp = Cp,
        w = W,
        dp_drho = DpDrho,
        dp_dt = DpDt,
        ln_phi = LnPhi,
    };

    internal static unsafe RawStateValuesF32* PinSpan(System.ReadOnlySpan<StateValuesF32> items, Pins pins)
    {
        var raw = new RawStateValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawStateValuesF32* PinOrNull(StateValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static StateValuesF32 FromRaw(in RawStateValuesF32 r) => new StateValuesF32(r.p, r.z, r.u, r.h, r.s, r.a, r.g, r.cv, r.cp, r.w, r.dp_drho, r.dp_dt, r.ln_phi);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSaturationValues
{
    public double p;
    public double rho_l;
    public double rho_v;
    public uint iterations;
}

/// <summary>Values of the C struct rm_helmholtz_saturation_values.</summary>
public readonly unsafe partial record struct SaturationValues(double P, double RhoL, double RhoV, uint Iterations)
{
    internal RawSaturationValues ToRaw(Pins pins) => new RawSaturationValues
    {
        p = P,
        rho_l = RhoL,
        rho_v = RhoV,
        iterations = Iterations,
    };

    internal static unsafe RawSaturationValues* PinSpan(System.ReadOnlySpan<SaturationValues> items, Pins pins)
    {
        var raw = new RawSaturationValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSaturationValues* PinOrNull(SaturationValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SaturationValues FromRaw(in RawSaturationValues r) => new SaturationValues(r.p, r.rho_l, r.rho_v, r.iterations);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSaturationValuesF32
{
    public float p;
    public float rho_l;
    public float rho_v;
    public uint iterations;
}

/// <summary>Values of the C struct rm_helmholtz_saturation_values_f32.</summary>
public readonly unsafe partial record struct SaturationValuesF32(float P, float RhoL, float RhoV, uint Iterations)
{
    internal RawSaturationValuesF32 ToRaw(Pins pins) => new RawSaturationValuesF32
    {
        p = P,
        rho_l = RhoL,
        rho_v = RhoV,
        iterations = Iterations,
    };

    internal static unsafe RawSaturationValuesF32* PinSpan(System.ReadOnlySpan<SaturationValuesF32> items, Pins pins)
    {
        var raw = new RawSaturationValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSaturationValuesF32* PinOrNull(SaturationValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SaturationValuesF32 FromRaw(in RawSaturationValuesF32 r) => new SaturationValuesF32(r.p, r.rho_l, r.rho_v, r.iterations);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSaturationPValues
{
    public double t;
    public double rho_l;
    public double rho_v;
    public uint iterations;
}

/// <summary>Values of the C struct rm_helmholtz_saturation_p_values.</summary>
public readonly unsafe partial record struct SaturationPValues(double T, double RhoL, double RhoV, uint Iterations)
{
    internal RawSaturationPValues ToRaw(Pins pins) => new RawSaturationPValues
    {
        t = T,
        rho_l = RhoL,
        rho_v = RhoV,
        iterations = Iterations,
    };

    internal static unsafe RawSaturationPValues* PinSpan(System.ReadOnlySpan<SaturationPValues> items, Pins pins)
    {
        var raw = new RawSaturationPValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSaturationPValues* PinOrNull(SaturationPValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SaturationPValues FromRaw(in RawSaturationPValues r) => new SaturationPValues(r.t, r.rho_l, r.rho_v, r.iterations);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSaturationPValuesF32
{
    public float t;
    public float rho_l;
    public float rho_v;
    public uint iterations;
}

/// <summary>Values of the C struct rm_helmholtz_saturation_p_values_f32.</summary>
public readonly unsafe partial record struct SaturationPValuesF32(float T, float RhoL, float RhoV, uint Iterations)
{
    internal RawSaturationPValuesF32 ToRaw(Pins pins) => new RawSaturationPValuesF32
    {
        t = T,
        rho_l = RhoL,
        rho_v = RhoV,
        iterations = Iterations,
    };

    internal static unsafe RawSaturationPValuesF32* PinSpan(System.ReadOnlySpan<SaturationPValuesF32> items, Pins pins)
    {
        var raw = new RawSaturationPValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSaturationPValuesF32* PinOrNull(SaturationPValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SaturationPValuesF32 FromRaw(in RawSaturationPValuesF32 r) => new SaturationPValuesF32(r.t, r.rho_l, r.rho_v, r.iterations);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawFlashValues
{
    public int phase;
    public double rho;
    public RawStateValues state;
}

/// <summary>Values of the C struct rm_helmholtz_flash_values.</summary>
public readonly unsafe partial record struct FlashValues(int Phase, double Rho, StateValues State)
{
    internal RawFlashValues ToRaw(Pins pins) => new RawFlashValues
    {
        phase = Phase,
        rho = Rho,
        state = State.ToRaw(pins),
    };

    internal static unsafe RawFlashValues* PinSpan(System.ReadOnlySpan<FlashValues> items, Pins pins)
    {
        var raw = new RawFlashValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawFlashValues* PinOrNull(FlashValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static FlashValues FromRaw(in RawFlashValues r) => new FlashValues(r.phase, r.rho, StateValues.FromRaw(r.state));
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawFlashValuesF32
{
    public int phase;
    public float rho;
    public RawStateValuesF32 state;
}

/// <summary>Values of the C struct rm_helmholtz_flash_values_f32.</summary>
public readonly unsafe partial record struct FlashValuesF32(int Phase, float Rho, StateValuesF32 State)
{
    internal RawFlashValuesF32 ToRaw(Pins pins) => new RawFlashValuesF32
    {
        phase = Phase,
        rho = Rho,
        state = State.ToRaw(pins),
    };

    internal static unsafe RawFlashValuesF32* PinSpan(System.ReadOnlySpan<FlashValuesF32> items, Pins pins)
    {
        var raw = new RawFlashValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawFlashValuesF32* PinOrNull(FlashValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static FlashValuesF32 FromRaw(in RawFlashValuesF32 r) => new FlashValuesF32(r.phase, r.rho, StateValuesF32.FromRaw(r.state));
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawStateDerivedValues
{
    public double kappa_t;
    public double alpha_p;
    public double mu_jt;
    public double kappa_s;
    public double gamma;
    public double kappa_isentropic;
}

/// <summary>Values of the C struct rm_helmholtz_state_derived_values.</summary>
public readonly unsafe partial record struct StateDerivedValues(double KappaT, double AlphaP, double MuJt, double KappaS, double Gamma, double KappaIsentropic)
{
    internal RawStateDerivedValues ToRaw(Pins pins) => new RawStateDerivedValues
    {
        kappa_t = KappaT,
        alpha_p = AlphaP,
        mu_jt = MuJt,
        kappa_s = KappaS,
        gamma = Gamma,
        kappa_isentropic = KappaIsentropic,
    };

    internal static unsafe RawStateDerivedValues* PinSpan(System.ReadOnlySpan<StateDerivedValues> items, Pins pins)
    {
        var raw = new RawStateDerivedValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawStateDerivedValues* PinOrNull(StateDerivedValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static StateDerivedValues FromRaw(in RawStateDerivedValues r) => new StateDerivedValues(r.kappa_t, r.alpha_p, r.mu_jt, r.kappa_s, r.gamma, r.kappa_isentropic);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawStateDerivedValuesF32
{
    public float kappa_t;
    public float alpha_p;
    public float mu_jt;
    public float kappa_s;
    public float gamma;
    public float kappa_isentropic;
}

/// <summary>Values of the C struct rm_helmholtz_state_derived_values_f32.</summary>
public readonly unsafe partial record struct StateDerivedValuesF32(float KappaT, float AlphaP, float MuJt, float KappaS, float Gamma, float KappaIsentropic)
{
    internal RawStateDerivedValuesF32 ToRaw(Pins pins) => new RawStateDerivedValuesF32
    {
        kappa_t = KappaT,
        alpha_p = AlphaP,
        mu_jt = MuJt,
        kappa_s = KappaS,
        gamma = Gamma,
        kappa_isentropic = KappaIsentropic,
    };

    internal static unsafe RawStateDerivedValuesF32* PinSpan(System.ReadOnlySpan<StateDerivedValuesF32> items, Pins pins)
    {
        var raw = new RawStateDerivedValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawStateDerivedValuesF32* PinOrNull(StateDerivedValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static StateDerivedValuesF32 FromRaw(in RawStateDerivedValuesF32 r) => new StateDerivedValuesF32(r.kappa_t, r.alpha_p, r.mu_jt, r.kappa_s, r.gamma, r.kappa_isentropic);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawVaporizationValues
{
    public RawSaturationValues sat;
    public double dh;
    public double ds;
    public double dp_dt;
}

/// <summary>Values of the C struct rm_helmholtz_vaporization_values.</summary>
public readonly unsafe partial record struct VaporizationValues(SaturationValues Sat, double Dh, double Ds, double DpDt)
{
    internal RawVaporizationValues ToRaw(Pins pins) => new RawVaporizationValues
    {
        sat = Sat.ToRaw(pins),
        dh = Dh,
        ds = Ds,
        dp_dt = DpDt,
    };

    internal static unsafe RawVaporizationValues* PinSpan(System.ReadOnlySpan<VaporizationValues> items, Pins pins)
    {
        var raw = new RawVaporizationValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawVaporizationValues* PinOrNull(VaporizationValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static VaporizationValues FromRaw(in RawVaporizationValues r) => new VaporizationValues(SaturationValues.FromRaw(r.sat), r.dh, r.ds, r.dp_dt);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawVaporizationValuesF32
{
    public RawSaturationValuesF32 sat;
    public float dh;
    public float ds;
    public float dp_dt;
}

/// <summary>Values of the C struct rm_helmholtz_vaporization_values_f32.</summary>
public readonly unsafe partial record struct VaporizationValuesF32(SaturationValuesF32 Sat, float Dh, float Ds, float DpDt)
{
    internal RawVaporizationValuesF32 ToRaw(Pins pins) => new RawVaporizationValuesF32
    {
        sat = Sat.ToRaw(pins),
        dh = Dh,
        ds = Ds,
        dp_dt = DpDt,
    };

    internal static unsafe RawVaporizationValuesF32* PinSpan(System.ReadOnlySpan<VaporizationValuesF32> items, Pins pins)
    {
        var raw = new RawVaporizationValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawVaporizationValuesF32* PinOrNull(VaporizationValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static VaporizationValuesF32 FromRaw(in RawVaporizationValuesF32 r) => new VaporizationValuesF32(SaturationValuesF32.FromRaw(r.sat), r.dh, r.ds, r.dp_dt);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSaturationSlopesValues
{
    public RawVaporizationValues vap;
    public double drho_l_dt;
    public double drho_v_dt;
    public double dh_l_dt;
    public double dh_v_dt;
    public double c_sat_l;
    public double c_sat_v;
}

/// <summary>Values of the C struct rm_helmholtz_saturation_slopes_values.</summary>
public readonly unsafe partial record struct SaturationSlopesValues(VaporizationValues Vap, double DrhoLDt, double DrhoVDt, double DhLDt, double DhVDt, double CSatL, double CSatV)
{
    internal RawSaturationSlopesValues ToRaw(Pins pins) => new RawSaturationSlopesValues
    {
        vap = Vap.ToRaw(pins),
        drho_l_dt = DrhoLDt,
        drho_v_dt = DrhoVDt,
        dh_l_dt = DhLDt,
        dh_v_dt = DhVDt,
        c_sat_l = CSatL,
        c_sat_v = CSatV,
    };

    internal static unsafe RawSaturationSlopesValues* PinSpan(System.ReadOnlySpan<SaturationSlopesValues> items, Pins pins)
    {
        var raw = new RawSaturationSlopesValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSaturationSlopesValues* PinOrNull(SaturationSlopesValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SaturationSlopesValues FromRaw(in RawSaturationSlopesValues r) => new SaturationSlopesValues(VaporizationValues.FromRaw(r.vap), r.drho_l_dt, r.drho_v_dt, r.dh_l_dt, r.dh_v_dt, r.c_sat_l, r.c_sat_v);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSaturationSlopesValuesF32
{
    public RawVaporizationValuesF32 vap;
    public float drho_l_dt;
    public float drho_v_dt;
    public float dh_l_dt;
    public float dh_v_dt;
    public float c_sat_l;
    public float c_sat_v;
}

/// <summary>Values of the C struct rm_helmholtz_saturation_slopes_values_f32.</summary>
public readonly unsafe partial record struct SaturationSlopesValuesF32(VaporizationValuesF32 Vap, float DrhoLDt, float DrhoVDt, float DhLDt, float DhVDt, float CSatL, float CSatV)
{
    internal RawSaturationSlopesValuesF32 ToRaw(Pins pins) => new RawSaturationSlopesValuesF32
    {
        vap = Vap.ToRaw(pins),
        drho_l_dt = DrhoLDt,
        drho_v_dt = DrhoVDt,
        dh_l_dt = DhLDt,
        dh_v_dt = DhVDt,
        c_sat_l = CSatL,
        c_sat_v = CSatV,
    };

    internal static unsafe RawSaturationSlopesValuesF32* PinSpan(System.ReadOnlySpan<SaturationSlopesValuesF32> items, Pins pins)
    {
        var raw = new RawSaturationSlopesValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSaturationSlopesValuesF32* PinOrNull(SaturationSlopesValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SaturationSlopesValuesF32 FromRaw(in RawSaturationSlopesValuesF32 r) => new SaturationSlopesValuesF32(VaporizationValuesF32.FromRaw(r.vap), r.drho_l_dt, r.drho_v_dt, r.dh_l_dt, r.dh_v_dt, r.c_sat_l, r.c_sat_v);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPxFlash
{
    public double t;
    public double rho;
    public double quality;
}

/// <summary>Values of the C struct rm_helmholtz_px_flash.</summary>
public readonly unsafe partial record struct PxFlash(double T, double Rho, double Quality)
{
    internal RawPxFlash ToRaw(Pins pins) => new RawPxFlash
    {
        t = T,
        rho = Rho,
        quality = Quality,
    };

    internal static unsafe RawPxFlash* PinSpan(System.ReadOnlySpan<PxFlash> items, Pins pins)
    {
        var raw = new RawPxFlash[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPxFlash* PinOrNull(PxFlash[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PxFlash FromRaw(in RawPxFlash r) => new PxFlash(r.t, r.rho, r.quality);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPxFlashF32
{
    public float t;
    public float rho;
    public float quality;
}

/// <summary>Values of the C struct rm_helmholtz_px_flash_f32.</summary>
public readonly unsafe partial record struct PxFlashF32(float T, float Rho, float Quality)
{
    internal RawPxFlashF32 ToRaw(Pins pins) => new RawPxFlashF32
    {
        t = T,
        rho = Rho,
        quality = Quality,
    };

    internal static unsafe RawPxFlashF32* PinSpan(System.ReadOnlySpan<PxFlashF32> items, Pins pins)
    {
        var raw = new RawPxFlashF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPxFlashF32* PinOrNull(PxFlashF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PxFlashF32 FromRaw(in RawPxFlashF32 r) => new PxFlashF32(r.t, r.rho, r.quality);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawQualityFlash
{
    public double t;
    public double p;
    public double rho_l;
    public double rho_v;
    public double rho;
    public double u;
    public double h;
    public double s;
}

/// <summary>Values of the C struct rm_helmholtz_quality_flash.</summary>
public readonly unsafe partial record struct QualityFlash(double T, double P, double RhoL, double RhoV, double Rho, double U, double H, double S)
{
    internal RawQualityFlash ToRaw(Pins pins) => new RawQualityFlash
    {
        t = T,
        p = P,
        rho_l = RhoL,
        rho_v = RhoV,
        rho = Rho,
        u = U,
        h = H,
        s = S,
    };

    internal static unsafe RawQualityFlash* PinSpan(System.ReadOnlySpan<QualityFlash> items, Pins pins)
    {
        var raw = new RawQualityFlash[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawQualityFlash* PinOrNull(QualityFlash[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static QualityFlash FromRaw(in RawQualityFlash r) => new QualityFlash(r.t, r.p, r.rho_l, r.rho_v, r.rho, r.u, r.h, r.s);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawQualityFlashF32
{
    public float t;
    public float p;
    public float rho_l;
    public float rho_v;
    public float rho;
    public float u;
    public float h;
    public float s;
}

/// <summary>Values of the C struct rm_helmholtz_quality_flash_f32.</summary>
public readonly unsafe partial record struct QualityFlashF32(float T, float P, float RhoL, float RhoV, float Rho, float U, float H, float S)
{
    internal RawQualityFlashF32 ToRaw(Pins pins) => new RawQualityFlashF32
    {
        t = T,
        p = P,
        rho_l = RhoL,
        rho_v = RhoV,
        rho = Rho,
        u = U,
        h = H,
        s = S,
    };

    internal static unsafe RawQualityFlashF32* PinSpan(System.ReadOnlySpan<QualityFlashF32> items, Pins pins)
    {
        var raw = new RawQualityFlashF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawQualityFlashF32* PinOrNull(QualityFlashF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static QualityFlashF32 FromRaw(in RawQualityFlashF32 r) => new QualityFlashF32(r.t, r.p, r.rho_l, r.rho_v, r.rho, r.u, r.h, r.s);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDensityFlash
{
    public int phase;
    public double quality;
    public RawStateValues state;
    public RawQualityFlash flash;
}

/// <summary>Values of the C struct rm_helmholtz_density_flash.</summary>
public readonly unsafe partial record struct DensityFlash(int Phase, double Quality, StateValues State, QualityFlash Flash)
{
    internal RawDensityFlash ToRaw(Pins pins) => new RawDensityFlash
    {
        phase = Phase,
        quality = Quality,
        state = State.ToRaw(pins),
        flash = Flash.ToRaw(pins),
    };

    internal static unsafe RawDensityFlash* PinSpan(System.ReadOnlySpan<DensityFlash> items, Pins pins)
    {
        var raw = new RawDensityFlash[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDensityFlash* PinOrNull(DensityFlash[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static DensityFlash FromRaw(in RawDensityFlash r) => new DensityFlash(r.phase, r.quality, StateValues.FromRaw(r.state), QualityFlash.FromRaw(r.flash));
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDensityFlashF32
{
    public int phase;
    public float quality;
    public RawStateValuesF32 state;
    public RawQualityFlashF32 flash;
}

/// <summary>Values of the C struct rm_helmholtz_density_flash_f32.</summary>
public readonly unsafe partial record struct DensityFlashF32(int Phase, float Quality, StateValuesF32 State, QualityFlashF32 Flash)
{
    internal RawDensityFlashF32 ToRaw(Pins pins) => new RawDensityFlashF32
    {
        phase = Phase,
        quality = Quality,
        state = State.ToRaw(pins),
        flash = Flash.ToRaw(pins),
    };

    internal static unsafe RawDensityFlashF32* PinSpan(System.ReadOnlySpan<DensityFlashF32> items, Pins pins)
    {
        var raw = new RawDensityFlashF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDensityFlashF32* PinOrNull(DensityFlashF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static DensityFlashF32 FromRaw(in RawDensityFlashF32 r) => new DensityFlashF32(r.phase, r.quality, StateValuesF32.FromRaw(r.state), QualityFlashF32.FromRaw(r.flash));
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDoubleExpTerm
{
    public double n;
    public uint d;
    public double t;
    public uint ld;
    public double gd;
    public uint lt;
    public double gt;
}

/// <summary>Values of the C struct rm_helmholtz_double_exp_term.</summary>
public readonly unsafe partial record struct DoubleExpTerm(double N, uint D, double T, uint Ld, double Gd, uint Lt, double Gt)
{
    internal RawDoubleExpTerm ToRaw(Pins pins) => new RawDoubleExpTerm
    {
        n = N,
        d = D,
        t = T,
        ld = Ld,
        gd = Gd,
        lt = Lt,
        gt = Gt,
    };

    internal static unsafe RawDoubleExpTerm* PinSpan(System.ReadOnlySpan<DoubleExpTerm> items, Pins pins)
    {
        var raw = new RawDoubleExpTerm[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDoubleExpTerm* PinOrNull(DoubleExpTerm[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static DoubleExpTerm FromRaw(in RawDoubleExpTerm r) => new DoubleExpTerm(r.n, r.d, r.t, r.ld, r.gd, r.lt, r.gt);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDoubleExpTermF32
{
    public float n;
    public uint d;
    public float t;
    public uint ld;
    public float gd;
    public uint lt;
    public float gt;
}

/// <summary>Values of the C struct rm_helmholtz_double_exp_term_f32.</summary>
public readonly unsafe partial record struct DoubleExpTermF32(float N, uint D, float T, uint Ld, float Gd, uint Lt, float Gt)
{
    internal RawDoubleExpTermF32 ToRaw(Pins pins) => new RawDoubleExpTermF32
    {
        n = N,
        d = D,
        t = T,
        ld = Ld,
        gd = Gd,
        lt = Lt,
        gt = Gt,
    };

    internal static unsafe RawDoubleExpTermF32* PinSpan(System.ReadOnlySpan<DoubleExpTermF32> items, Pins pins)
    {
        var raw = new RawDoubleExpTermF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDoubleExpTermF32* PinOrNull(DoubleExpTermF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static DoubleExpTermF32 FromRaw(in RawDoubleExpTermF32 r) => new DoubleExpTermF32(r.n, r.d, r.t, r.ld, r.gd, r.lt, r.gt);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSpinodal
{
    public double rho_v;
    public double rho_l;
}

/// <summary>Values of the C struct rm_helmholtz_spinodal.</summary>
public readonly unsafe partial record struct Spinodal(double RhoV, double RhoL)
{
    internal RawSpinodal ToRaw(Pins pins) => new RawSpinodal
    {
        rho_v = RhoV,
        rho_l = RhoL,
    };

    internal static unsafe RawSpinodal* PinSpan(System.ReadOnlySpan<Spinodal> items, Pins pins)
    {
        var raw = new RawSpinodal[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSpinodal* PinOrNull(Spinodal[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static Spinodal FromRaw(in RawSpinodal r) => new Spinodal(r.rho_v, r.rho_l);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawSpinodalF32
{
    public float rho_v;
    public float rho_l;
}

/// <summary>Values of the C struct rm_helmholtz_spinodal_f32.</summary>
public readonly unsafe partial record struct SpinodalF32(float RhoV, float RhoL)
{
    internal RawSpinodalF32 ToRaw(Pins pins) => new RawSpinodalF32
    {
        rho_v = RhoV,
        rho_l = RhoL,
    };

    internal static unsafe RawSpinodalF32* PinSpan(System.ReadOnlySpan<SpinodalF32> items, Pins pins)
    {
        var raw = new RawSpinodalF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawSpinodalF32* PinOrNull(SpinodalF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static SpinodalF32 FromRaw(in RawSpinodalF32 r) => new SpinodalF32(r.rho_v, r.rho_l);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawCriticalPointValues
{
    public double t;
    public double rho;
    public double p;
    public uint iterations;
}

/// <summary>Values of the C struct rm_helmholtz_critical_point_values.</summary>
public readonly unsafe partial record struct CriticalPointValues(double T, double Rho, double P, uint Iterations)
{
    internal RawCriticalPointValues ToRaw(Pins pins) => new RawCriticalPointValues
    {
        t = T,
        rho = Rho,
        p = P,
        iterations = Iterations,
    };

    internal static unsafe RawCriticalPointValues* PinSpan(System.ReadOnlySpan<CriticalPointValues> items, Pins pins)
    {
        var raw = new RawCriticalPointValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawCriticalPointValues* PinOrNull(CriticalPointValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static CriticalPointValues FromRaw(in RawCriticalPointValues r) => new CriticalPointValues(r.t, r.rho, r.p, r.iterations);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawCriticalPointValuesF32
{
    public float t;
    public float rho;
    public float p;
    public uint iterations;
}

/// <summary>Values of the C struct rm_helmholtz_critical_point_values_f32.</summary>
public readonly unsafe partial record struct CriticalPointValuesF32(float T, float Rho, float P, uint Iterations)
{
    internal RawCriticalPointValuesF32 ToRaw(Pins pins) => new RawCriticalPointValuesF32
    {
        t = T,
        rho = Rho,
        p = P,
        iterations = Iterations,
    };

    internal static unsafe RawCriticalPointValuesF32* PinSpan(System.ReadOnlySpan<CriticalPointValuesF32> items, Pins pins)
    {
        var raw = new RawCriticalPointValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawCriticalPointValuesF32* PinOrNull(CriticalPointValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static CriticalPointValuesF32 FromRaw(in RawCriticalPointValuesF32 r) => new CriticalPointValuesF32(r.t, r.rho, r.p, r.iterations);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawWaterConductivityCritical
{
    public double cp;
    public double cv;
    public double viscosity;
    public double drho_dp;
    public double drho_dp_ref;
}

/// <summary>Values of the C struct rm_helmholtz_water_conductivity_critical.</summary>
public readonly unsafe partial record struct WaterConductivityCritical(double Cp, double Cv, double Viscosity, double DrhoDp, double DrhoDpRef)
{
    internal RawWaterConductivityCritical ToRaw(Pins pins) => new RawWaterConductivityCritical
    {
        cp = Cp,
        cv = Cv,
        viscosity = Viscosity,
        drho_dp = DrhoDp,
        drho_dp_ref = DrhoDpRef,
    };

    internal static unsafe RawWaterConductivityCritical* PinSpan(System.ReadOnlySpan<WaterConductivityCritical> items, Pins pins)
    {
        var raw = new RawWaterConductivityCritical[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawWaterConductivityCritical* PinOrNull(WaterConductivityCritical[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static WaterConductivityCritical FromRaw(in RawWaterConductivityCritical r) => new WaterConductivityCritical(r.cp, r.cv, r.viscosity, r.drho_dp, r.drho_dp_ref);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawWaterConductivityCriticalF32
{
    public float cp;
    public float cv;
    public float viscosity;
    public float drho_dp;
    public float drho_dp_ref;
}

/// <summary>Values of the C struct rm_helmholtz_water_conductivity_critical_f32.</summary>
public readonly unsafe partial record struct WaterConductivityCriticalF32(float Cp, float Cv, float Viscosity, float DrhoDp, float DrhoDpRef)
{
    internal RawWaterConductivityCriticalF32 ToRaw(Pins pins) => new RawWaterConductivityCriticalF32
    {
        cp = Cp,
        cv = Cv,
        viscosity = Viscosity,
        drho_dp = DrhoDp,
        drho_dp_ref = DrhoDpRef,
    };

    internal static unsafe RawWaterConductivityCriticalF32* PinSpan(System.ReadOnlySpan<WaterConductivityCriticalF32> items, Pins pins)
    {
        var raw = new RawWaterConductivityCriticalF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawWaterConductivityCriticalF32* PinOrNull(WaterConductivityCriticalF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static WaterConductivityCriticalF32 FromRaw(in RawWaterConductivityCriticalF32 r) => new WaterConductivityCriticalF32(r.cp, r.cv, r.viscosity, r.drho_dp, r.drho_dp_ref);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawMeltingRangeValues
{
    public double lo;
    public double hi;
}

/// <summary>Values of the C struct rm_helmholtz_melting_range_values.</summary>
public readonly unsafe partial record struct MeltingRangeValues(double Lo, double Hi)
{
    internal RawMeltingRangeValues ToRaw(Pins pins) => new RawMeltingRangeValues
    {
        lo = Lo,
        hi = Hi,
    };

    internal static unsafe RawMeltingRangeValues* PinSpan(System.ReadOnlySpan<MeltingRangeValues> items, Pins pins)
    {
        var raw = new RawMeltingRangeValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawMeltingRangeValues* PinOrNull(MeltingRangeValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static MeltingRangeValues FromRaw(in RawMeltingRangeValues r) => new MeltingRangeValues(r.lo, r.hi);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawMeltingRangeValuesF32
{
    public float lo;
    public float hi;
}

/// <summary>Values of the C struct rm_helmholtz_melting_range_values_f32.</summary>
public readonly unsafe partial record struct MeltingRangeValuesF32(float Lo, float Hi)
{
    internal RawMeltingRangeValuesF32 ToRaw(Pins pins) => new RawMeltingRangeValuesF32
    {
        lo = Lo,
        hi = Hi,
    };

    internal static unsafe RawMeltingRangeValuesF32* PinSpan(System.ReadOnlySpan<MeltingRangeValuesF32> items, Pins pins)
    {
        var raw = new RawMeltingRangeValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawMeltingRangeValuesF32* PinOrNull(MeltingRangeValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static MeltingRangeValuesF32 FromRaw(in RawMeltingRangeValuesF32 r) => new MeltingRangeValuesF32(r.lo, r.hi);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawGergTerm
{
    public double n;
    public uint d;
    public double t;
    public double eta;
    public double epsilon;
    public double beta;
    public double gamma;
}

/// <summary>Values of the C struct rm_helmholtz_gerg_term.</summary>
public readonly unsafe partial record struct GergTerm(double N, uint D, double T, double Eta, double Epsilon, double Beta, double Gamma)
{
    internal RawGergTerm ToRaw(Pins pins) => new RawGergTerm
    {
        n = N,
        d = D,
        t = T,
        eta = Eta,
        epsilon = Epsilon,
        beta = Beta,
        gamma = Gamma,
    };

    internal static unsafe RawGergTerm* PinSpan(System.ReadOnlySpan<GergTerm> items, Pins pins)
    {
        var raw = new RawGergTerm[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawGergTerm* PinOrNull(GergTerm[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static GergTerm FromRaw(in RawGergTerm r) => new GergTerm(r.n, r.d, r.t, r.eta, r.epsilon, r.beta, r.gamma);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawGergTermF32
{
    public float n;
    public uint d;
    public float t;
    public float eta;
    public float epsilon;
    public float beta;
    public float gamma;
}

/// <summary>Values of the C struct rm_helmholtz_gerg_term_f32.</summary>
public readonly unsafe partial record struct GergTermF32(float N, uint D, float T, float Eta, float Epsilon, float Beta, float Gamma)
{
    internal RawGergTermF32 ToRaw(Pins pins) => new RawGergTermF32
    {
        n = N,
        d = D,
        t = T,
        eta = Eta,
        epsilon = Epsilon,
        beta = Beta,
        gamma = Gamma,
    };

    internal static unsafe RawGergTermF32* PinSpan(System.ReadOnlySpan<GergTermF32> items, Pins pins)
    {
        var raw = new RawGergTermF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawGergTermF32* PinOrNull(GergTermF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static GergTermF32 FromRaw(in RawGergTermF32 r) => new GergTermF32(r.n, r.d, r.t, r.eta, r.epsilon, r.beta, r.gamma);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPureCritical
{
    public double t_c;
    public double rho_c;
}

/// <summary>Values of the C struct rm_helmholtz_pure_critical.</summary>
public readonly unsafe partial record struct PureCritical(double TC, double RhoC)
{
    internal RawPureCritical ToRaw(Pins pins) => new RawPureCritical
    {
        t_c = TC,
        rho_c = RhoC,
    };

    internal static unsafe RawPureCritical* PinSpan(System.ReadOnlySpan<PureCritical> items, Pins pins)
    {
        var raw = new RawPureCritical[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPureCritical* PinOrNull(PureCritical[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PureCritical FromRaw(in RawPureCritical r) => new PureCritical(r.t_c, r.rho_c);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawPureCriticalF32
{
    public float t_c;
    public float rho_c;
}

/// <summary>Values of the C struct rm_helmholtz_pure_critical_f32.</summary>
public readonly unsafe partial record struct PureCriticalF32(float TC, float RhoC)
{
    internal RawPureCriticalF32 ToRaw(Pins pins) => new RawPureCriticalF32
    {
        t_c = TC,
        rho_c = RhoC,
    };

    internal static unsafe RawPureCriticalF32* PinSpan(System.ReadOnlySpan<PureCriticalF32> items, Pins pins)
    {
        var raw = new RawPureCriticalF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawPureCriticalF32* PinOrNull(PureCriticalF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static PureCriticalF32 FromRaw(in RawPureCriticalF32 r) => new PureCriticalF32(r.t_c, r.rho_c);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawGergPair
{
    public double beta_t;
    public double gamma_t;
    public double beta_v;
    public double gamma_v;
}

/// <summary>Values of the C struct rm_helmholtz_gerg_pair.</summary>
public readonly unsafe partial record struct GergPair(double BetaT, double GammaT, double BetaV, double GammaV)
{
    internal RawGergPair ToRaw(Pins pins) => new RawGergPair
    {
        beta_t = BetaT,
        gamma_t = GammaT,
        beta_v = BetaV,
        gamma_v = GammaV,
    };

    internal static unsafe RawGergPair* PinSpan(System.ReadOnlySpan<GergPair> items, Pins pins)
    {
        var raw = new RawGergPair[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawGergPair* PinOrNull(GergPair[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static GergPair FromRaw(in RawGergPair r) => new GergPair(r.beta_t, r.gamma_t, r.beta_v, r.gamma_v);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawGergPairF32
{
    public float beta_t;
    public float gamma_t;
    public float beta_v;
    public float gamma_v;
}

/// <summary>Values of the C struct rm_helmholtz_gerg_pair_f32.</summary>
public readonly unsafe partial record struct GergPairF32(float BetaT, float GammaT, float BetaV, float GammaV)
{
    internal RawGergPairF32 ToRaw(Pins pins) => new RawGergPairF32
    {
        beta_t = BetaT,
        gamma_t = GammaT,
        beta_v = BetaV,
        gamma_v = GammaV,
    };

    internal static unsafe RawGergPairF32* PinSpan(System.ReadOnlySpan<GergPairF32> items, Pins pins)
    {
        var raw = new RawGergPairF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawGergPairF32* PinOrNull(GergPairF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static GergPairF32 FromRaw(in RawGergPairF32 r) => new GergPairF32(r.beta_t, r.gamma_t, r.beta_v, r.gamma_v);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawLjPair
{
    public double zeta_t;
    public double zeta_v;
}

/// <summary>Values of the C struct rm_helmholtz_lj_pair.</summary>
public readonly unsafe partial record struct LjPair(double ZetaT, double ZetaV)
{
    internal RawLjPair ToRaw(Pins pins) => new RawLjPair
    {
        zeta_t = ZetaT,
        zeta_v = ZetaV,
    };

    internal static unsafe RawLjPair* PinSpan(System.ReadOnlySpan<LjPair> items, Pins pins)
    {
        var raw = new RawLjPair[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawLjPair* PinOrNull(LjPair[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static LjPair FromRaw(in RawLjPair r) => new LjPair(r.zeta_t, r.zeta_v);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawLjPairF32
{
    public float zeta_t;
    public float zeta_v;
}

/// <summary>Values of the C struct rm_helmholtz_lj_pair_f32.</summary>
public readonly unsafe partial record struct LjPairF32(float ZetaT, float ZetaV)
{
    internal RawLjPairF32 ToRaw(Pins pins) => new RawLjPairF32
    {
        zeta_t = ZetaT,
        zeta_v = ZetaV,
    };

    internal static unsafe RawLjPairF32* PinSpan(System.ReadOnlySpan<LjPairF32> items, Pins pins)
    {
        var raw = new RawLjPairF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawLjPairF32* PinOrNull(LjPairF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static LjPairF32 FromRaw(in RawLjPairF32 r) => new LjPairF32(r.zeta_t, r.zeta_v);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawReducing
{
    public double t_r;
    public double rho_r;
}

/// <summary>Values of the C struct rm_helmholtz_reducing.</summary>
public readonly unsafe partial record struct Reducing(double TR, double RhoR)
{
    internal RawReducing ToRaw(Pins pins) => new RawReducing
    {
        t_r = TR,
        rho_r = RhoR,
    };

    internal static unsafe RawReducing* PinSpan(System.ReadOnlySpan<Reducing> items, Pins pins)
    {
        var raw = new RawReducing[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawReducing* PinOrNull(Reducing[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static Reducing FromRaw(in RawReducing r) => new Reducing(r.t_r, r.rho_r);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawReducingF32
{
    public float t_r;
    public float rho_r;
}

/// <summary>Values of the C struct rm_helmholtz_reducing_f32.</summary>
public readonly unsafe partial record struct ReducingF32(float TR, float RhoR)
{
    internal RawReducingF32 ToRaw(Pins pins) => new RawReducingF32
    {
        t_r = TR,
        rho_r = RhoR,
    };

    internal static unsafe RawReducingF32* PinSpan(System.ReadOnlySpan<ReducingF32> items, Pins pins)
    {
        var raw = new RawReducingF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawReducingF32* PinOrNull(ReducingF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static ReducingF32 FromRaw(in RawReducingF32 r) => new ReducingF32(r.t_r, r.rho_r);
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawComponent
{
    public RawPureCritical critical;
    public RawIdeal ideal;
    public RawResidual residual;
}

/// <summary>Values of the C struct rm_helmholtz_component.</summary>
public readonly unsafe partial record struct Component(PureCritical Critical, Ideal Ideal, Residual Residual)
{
    internal RawComponent ToRaw(Pins pins) => new RawComponent
    {
        critical = Critical.ToRaw(pins),
        ideal = Ideal.ToRaw(pins),
        residual = Residual.ToRaw(pins),
    };

    internal static unsafe RawComponent* PinSpan(System.ReadOnlySpan<Component> items, Pins pins)
    {
        var raw = new RawComponent[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawComponent* PinOrNull(Component[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawComponentF32
{
    public RawPureCriticalF32 critical;
    public RawIdealF32 ideal;
    public RawResidualF32 residual;
}

/// <summary>Values of the C struct rm_helmholtz_component_f32.</summary>
public readonly unsafe partial record struct ComponentF32(PureCriticalF32 Critical, IdealF32 Ideal, ResidualF32 Residual)
{
    internal RawComponentF32 ToRaw(Pins pins) => new RawComponentF32
    {
        critical = Critical.ToRaw(pins),
        ideal = Ideal.ToRaw(pins),
        residual = Residual.ToRaw(pins),
    };

    internal static unsafe RawComponentF32* PinSpan(System.ReadOnlySpan<ComponentF32> items, Pins pins)
    {
        var raw = new RawComponentF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawComponentF32* PinOrNull(ComponentF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDeparturePair
{
    public double f;
    public RawPowerTerm* power;
    public nuint power_len;
    public RawGergTerm* gerg;
    public nuint gerg_len;
}

/// <summary>Values of the C struct rm_helmholtz_departure_pair.</summary>
public readonly unsafe partial record struct DeparturePair(double F, PowerTerm[] Power, GergTerm[] Gerg)
{
    internal RawDeparturePair ToRaw(Pins pins) => new RawDeparturePair
    {
        f = F,
        power = PowerTerm.PinOrNull(Power, pins),
        power_len = (nuint)(Power?.Length ?? 0),
        gerg = GergTerm.PinOrNull(Gerg, pins),
        gerg_len = (nuint)(Gerg?.Length ?? 0),
    };

    internal static unsafe RawDeparturePair* PinSpan(System.ReadOnlySpan<DeparturePair> items, Pins pins)
    {
        var raw = new RawDeparturePair[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDeparturePair* PinOrNull(DeparturePair[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawDeparturePairF32
{
    public float f;
    public RawPowerTermF32* power;
    public nuint power_len;
    public RawGergTermF32* gerg;
    public nuint gerg_len;
}

/// <summary>Values of the C struct rm_helmholtz_departure_pair_f32.</summary>
public readonly unsafe partial record struct DeparturePairF32(float F, PowerTermF32[] Power, GergTermF32[] Gerg)
{
    internal RawDeparturePairF32 ToRaw(Pins pins) => new RawDeparturePairF32
    {
        f = F,
        power = PowerTermF32.PinOrNull(Power, pins),
        power_len = (nuint)(Power?.Length ?? 0),
        gerg = GergTermF32.PinOrNull(Gerg, pins),
        gerg_len = (nuint)(Gerg?.Length ?? 0),
    };

    internal static unsafe RawDeparturePairF32* PinSpan(System.ReadOnlySpan<DeparturePairF32> items, Pins pins)
    {
        var raw = new RawDeparturePairF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawDeparturePairF32* PinOrNull(DeparturePairF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawMixtureValues
{
    public RawDerivs ideal;
    public RawDerivs residual;
}

/// <summary>Values of the C struct rm_helmholtz_mixture_values.</summary>
public readonly unsafe partial record struct MixtureValues(Derivs Ideal, Derivs Residual)
{
    internal RawMixtureValues ToRaw(Pins pins) => new RawMixtureValues
    {
        ideal = Ideal.ToRaw(pins),
        residual = Residual.ToRaw(pins),
    };

    internal static unsafe RawMixtureValues* PinSpan(System.ReadOnlySpan<MixtureValues> items, Pins pins)
    {
        var raw = new RawMixtureValues[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawMixtureValues* PinOrNull(MixtureValues[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static MixtureValues FromRaw(in RawMixtureValues r) => new MixtureValues(Derivs.FromRaw(r.ideal), Derivs.FromRaw(r.residual));
}

[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
internal unsafe struct RawMixtureValuesF32
{
    public RawDerivsF32 ideal;
    public RawDerivsF32 residual;
}

/// <summary>Values of the C struct rm_helmholtz_mixture_values_f32.</summary>
public readonly unsafe partial record struct MixtureValuesF32(DerivsF32 Ideal, DerivsF32 Residual)
{
    internal RawMixtureValuesF32 ToRaw(Pins pins) => new RawMixtureValuesF32
    {
        ideal = Ideal.ToRaw(pins),
        residual = Residual.ToRaw(pins),
    };

    internal static unsafe RawMixtureValuesF32* PinSpan(System.ReadOnlySpan<MixtureValuesF32> items, Pins pins)
    {
        var raw = new RawMixtureValuesF32[items.Length];
        for (var i = 0; i < raw.Length; i++)
        {
            raw[i] = items[i].ToRaw(pins);
        }

        return pins.Pin(raw);
    }

    internal static unsafe RawMixtureValuesF32* PinOrNull(MixtureValuesF32[]? items, Pins pins) => items is { Length: > 0 } ? PinSpan(items, pins) : null;

    internal static MixtureValuesF32 FromRaw(in RawMixtureValuesF32 r) => new MixtureValuesF32(DerivsF32.FromRaw(r.ideal), DerivsF32.FromRaw(r.residual));
}
