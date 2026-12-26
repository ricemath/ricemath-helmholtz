#nullable enable
using System.Runtime.InteropServices;

namespace RiceMath.Helmholtz;

[StructLayout(LayoutKind.Sequential)]
internal struct RawMeasuredOut
{
    public double value;
    public double std_dev;
    public int note;
}

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_pressure_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double pCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_pressure_dt_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double pCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_liquid_density_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_liquid_density_dt_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_vapor_density_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_vapor_density_dt_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_surface_tension_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_surface_tension_dt_propagate(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_viscosity_propagate(double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_viscosity_enhanced_propagate(double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_conductivity_propagate(double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_conductivity_enhanced_propagate(double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_sublimation_pressure_propagate(double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_melting_pressure_propagate(int ice, double* value, double* stdDev, double* correlation, RawMeasuredOut* @out, double* outGrad, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial nint rm_helmholtz_note_text(int note);
}
