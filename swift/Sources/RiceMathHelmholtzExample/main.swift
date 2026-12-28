import RiceMathHelmholtz

do {
    let viscosity = try Helmholtz.waterViscosity(t: 298.15, rho: 998.0)
    print("viscosity = \(viscosity) Pa s")
    let measured = try Helmholtz.waterViscosity(
        t: Measured(value: 298.15, stdDev: 0.5), rho: Measured(value: 998.0, stdDev: 1.0))
    print("viscosity = \(measured.value) Pa s, standard deviation \(measured.stdDev) Pa s")
    print("note: \(measured.note) \"\(measured.noteText)\"")
    _ = try Helmholtz.waterViscosity(t: -1.0, rho: 998.0)
} catch let error as HelmholtzError {
    print("error kind: \(error.kind)")
    print("field: \(error.field)")
}
