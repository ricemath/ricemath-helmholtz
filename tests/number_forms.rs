//! Number-form lists, successful examples and integer input boundaries.
use ricemath_helmholtz as crate_api;

#[test]
fn every_list_example_succeeds() {
    assert!(
        crate_api::ancillary::ancillary_pressure(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.8
        )
        .is_ok(),
        "ancillary_pressure"
    );
    assert!(
        crate_api::ancillary::ancillary_liquid_density(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.8
        )
        .is_ok(),
        "ancillary_liquid_density"
    );
    assert!(
        crate_api::ancillary::ancillary_vapor_density(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.8
        )
        .is_ok(),
        "ancillary_vapor_density"
    );
    assert!(
        crate_api::ancillary::surface_tension(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            0.8
        )
        .is_ok(),
        "surface_tension"
    );
    assert!(
        crate_api::ancillary::surface_tension_dt(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            0.8
        )
        .is_ok(),
        "surface_tension_dt"
    );
    assert!(
        crate_api::ancillary::ancillary_pressure_dt(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.8
        )
        .is_ok(),
        "ancillary_pressure_dt"
    );
    assert!(
        crate_api::ancillary::ancillary_liquid_density_dt(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.8
        )
        .is_ok(),
        "ancillary_liquid_density_dt"
    );
    assert!(
        crate_api::ancillary::ancillary_vapor_density_dt(
            &[crate_api::ancillary::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.8
        )
        .is_ok(),
        "ancillary_vapor_density_dt"
    );
    assert!(
        crate_api::critical::critical_point(
            &crate_api::critical::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            1.1,
            0.9
        )
        .is_ok(),
        "critical_point"
    );
    assert!(
        crate_api::critical::saturation_t_from_ancillary(
            &crate_api::critical::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            &[crate_api::critical::AncillaryTerm { n: 3.0, t: 0.5 }],
            &[crate_api::critical::AncillaryTerm { n: -4.0, t: 0.5 }],
            0.8
        )
        .is_ok(),
        "saturation_t_from_ancillary"
    );
    assert!(
        crate_api::critical::saturation_t_from_spinodal(
            &crate_api::critical::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8
        )
        .is_ok(),
        "saturation_t_from_spinodal"
    );
    assert!(
        crate_api::density::density_pt(
            &crate_api::density::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.3,
            3.0,
            crate_api::density::Phase::Vapor
        )
        .is_ok(),
        "density_pt"
    );
    assert!(
        crate_api::density::spinodal_densities(
            &crate_api::density::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8
        )
        .is_ok(),
        "spinodal_densities"
    );
    assert!(
        crate_api::flash::flash_pt(
            &crate_api::flash::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.3,
            3.0
        )
        .is_ok(),
        "flash_pt"
    );
    assert!(
        crate_api::flash::flash_ph(
            &crate_api::flash::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.3,
            7.5,
            2.0,
            4.0
        )
        .is_ok(),
        "flash_ph"
    );
    assert!(
        crate_api::flash::flash_ps(
            &crate_api::flash::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.3,
            0.0,
            2.0,
            4.0
        )
        .is_ok(),
        "flash_ps"
    );
    assert!(
        crate_api::flash::flash_tq(
            &crate_api::flash::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8,
            0.5,
            2.5,
            0.1
        )
        .is_ok(),
        "flash_tq"
    );
    assert!(
        crate_api::flash::flash_pq(
            &crate_api::flash::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.1,
            0.5,
            0.8,
            2.5,
            0.1
        )
        .is_ok(),
        "flash_pq"
    );
    assert!(
        crate_api::flash::flash_trho(
            &crate_api::flash::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8,
            0.5,
            2.5,
            0.1
        )
        .is_ok(),
        "flash_trho"
    );
    assert!(
        crate_api::gerg::gerg_terms(&[], 0.5, 1.0).is_ok(),
        "gerg_terms"
    );
    assert!(
        crate_api::ideal::alpha0(
            &crate_api::ideal::Ideal {
                a1: 0.0,
                a2: 0.0,
                c: 1.5,
                power: &[],
                planck: &[]
            },
            0.5,
            1.0
        )
        .is_ok(),
        "alpha0"
    );
    assert!(
        crate_api::ideal::sinh_cosh_terms(
            &[crate_api::ideal::PlanckEinstein { v: 1.0, theta: 1.0 }],
            &[crate_api::ideal::PlanckEinstein { v: 0.5, theta: 2.0 }],
            1.0
        )
        .is_ok(),
        "sinh_cosh_terms"
    );
    assert!(
        crate_api::mixture::reducing_gerg(
            &[1.0],
            &[PureCritical {
                t_c: 1.0,
                rho_c: 1.0
            }],
            &[],
            &mut [0.0; 1],
            &mut [0.0; 1]
        )
        .is_ok(),
        "reducing_gerg"
    );
    assert!(
        crate_api::mixture::reducing_lj(
            &[1.0],
            &[PureCritical {
                t_c: 1.0,
                rho_c: 1.0
            }],
            &[],
            &mut [0.0; 1],
            &mut [0.0; 1]
        )
        .is_ok(),
        "reducing_lj"
    );
    assert!(
        crate_api::mixture::mixture_alpha(
            &[1.0],
            &[Component {
                critical: PureCritical {
                    t_c: 1.0,
                    rho_c: 1.0
                },
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            }],
            Reducing {
                t_r: 1.0,
                rho_r: 1.0
            },
            0.5,
            1.0,
            &mut [0.0; 1],
            &mut [0.0; 1]
        )
        .is_ok(),
        "mixture_alpha"
    );
    assert!(
        crate_api::mixture::departure(&[1.0], &[], 0.5, 1.0, &mut [0.0; 1]).is_ok(),
        "departure"
    );
    assert!(
        crate_api::mixture::mixture_alpha_departure(
            &[1.0],
            &[Component {
                critical: PureCritical {
                    t_c: 1.0,
                    rho_c: 1.0
                },
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            }],
            Reducing {
                t_r: 1.0,
                rho_r: 1.0
            },
            &[],
            0.5,
            1.0,
            &mut [0.0; 1],
            &mut [0.0; 1]
        )
        .is_ok(),
        "mixture_alpha_departure"
    );
    assert!(
        crate_api::residual::power_terms(
            &[
                crate_api::residual::PowerTerm {
                    n: -1.0,
                    d: 1,
                    t: 1.0,
                    l: 0,
                    gamma: 0.0
                },
                crate_api::residual::PowerTerm {
                    n: 1.0 / 6.0,
                    d: 2,
                    t: 1.0,
                    l: 0,
                    gamma: 0.0
                }
            ],
            0.5,
            1.0
        )
        .is_ok(),
        "power_terms"
    );
    assert!(
        crate_api::residual::gauss_terms(&[], 0.5, 1.0).is_ok(),
        "gauss_terms"
    );
    assert!(
        crate_api::residual::nonanalytic_terms(&[], 0.5, 1.0).is_ok(),
        "nonanalytic_terms"
    );
    assert!(
        crate_api::residual::alphar(
            &crate_api::residual::Residual {
                power: &[],
                gauss: &[],
                nonanalytic: &[]
            },
            0.5,
            1.0
        )
        .is_ok(),
        "alphar"
    );
    assert!(
        crate_api::residual::double_exp_terms(&[], 0.5, 1.0).is_ok(),
        "double_exp_terms"
    );
    assert!(
        crate_api::saturation::vaporization(
            &crate_api::saturation::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8,
            2.5,
            0.1
        )
        .is_ok(),
        "vaporization"
    );
    assert!(
        crate_api::saturation::saturation_slopes(
            &crate_api::saturation::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8,
            2.5,
            0.1
        )
        .is_ok(),
        "saturation_slopes"
    );
    assert!(
        crate_api::saturation::saturation_t(
            &crate_api::saturation::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.8,
            2.5,
            0.1
        )
        .is_ok(),
        "saturation_t"
    );
    assert!(
        crate_api::saturation_p::saturation_p(
            &crate_api::saturation_p::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.1,
            0.8,
            2.5,
            0.1
        )
        .is_ok(),
        "saturation_p"
    );
    assert!(
        crate_api::saturation_p::ancillary_temperature(
            &[crate_api::saturation_p::AncillaryTerm { n: -1.0, t: 1.0 }],
            1.0,
            1.0,
            0.5,
            0.8
        )
        .is_ok(),
        "ancillary_temperature"
    );
    assert!(
        crate_api::saturation_p::saturation_p_from_ancillary(
            &crate_api::saturation_p::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: 1.0 / 6.0,
                            d: 2,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            &[crate_api::saturation_p::AncillaryTerm { n: -1.0, t: 1.0 }],
            &[crate_api::saturation_p::AncillaryTerm { n: 3.0, t: 0.5 }],
            &[crate_api::saturation_p::AncillaryTerm { n: -4.0, t: 0.5 }],
            0.5,
            0.2
        )
        .is_ok(),
        "saturation_p_from_ancillary"
    );
    assert!(
        crate_api::state::state_derived(
            &crate_api::state::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            3.0,
            0.1
        )
        .is_ok(),
        "state_derived"
    );
    assert!(
        crate_api::state::state(
            &crate_api::state::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            3.0,
            0.1
        )
        .is_ok(),
        "state"
    );
    assert!(
        crate_api::virial::virial_b(
            &crate_api::virial::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: 1.0,
                            d: 1,
                            t: 0.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            3.0
        )
        .is_ok(),
        "virial_b"
    );
    assert!(
        crate_api::virial::virial_c(
            &crate_api::virial::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: 1.0,
                            d: 1,
                            t: 0.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            3.0
        )
        .is_ok(),
        "virial_c"
    );
    assert!(
        crate_api::virial::boyle_temperature(
            &crate_api::virial::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: 1.0,
                            d: 1,
                            t: 0.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            0.5,
            1.5
        )
        .is_ok(),
        "boyle_temperature"
    );
    assert!(
        crate_api::virial::virial_b_dt(
            &crate_api::virial::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: 1.0,
                            d: 1,
                            t: 0.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            3.0
        )
        .is_ok(),
        "virial_b_dt"
    );
    assert!(
        crate_api::virial::joule_thomson_zero_density(
            &crate_api::virial::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: 1.0,
                            d: 1,
                            t: 0.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            3.0
        )
        .is_ok(),
        "joule_thomson_zero_density"
    );
    assert!(
        crate_api::virial::joule_thomson_inversion_zero_density(
            &crate_api::virial::Fluid {
                t_red: 1.0,
                rho_red: 1.0,
                r: 1.0,
                molar_mass: 1.0,
                t_crit: 1.0,
                p_crit: 1.0 / 3.0,
                rho_crit: 1.0,
                rho_max: 4.0,
                ideal: crate_api::Ideal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.5,
                    power: &[],
                    planck: &[]
                },
                residual: crate_api::Residual {
                    power: &[
                        crate_api::PowerTerm {
                            n: 1.0,
                            d: 1,
                            t: 0.0,
                            l: 0,
                            gamma: 0.0
                        },
                        crate_api::PowerTerm {
                            n: -1.0,
                            d: 1,
                            t: 1.0,
                            l: 0,
                            gamma: 0.0
                        }
                    ],
                    gauss: &[],
                    nonanalytic: &[]
                }
            },
            1.5,
            2.5
        )
        .is_ok(),
        "joule_thomson_inversion_zero_density"
    );
    assert!(
        crate_api::water_conductivity::water_conductivity(298.15_f64, 998.0).is_ok(),
        "water_conductivity"
    );
    assert!(
        crate_api::water_conductivity::water_conductivity_enhanced(
            298.15,
            998.0,
            &crate_api::water_conductivity::WaterConductivityCritical {
                cp: 4200.0,
                cv: 4100.0,
                viscosity: 0.001,
                drho_dp: 0.0,
                drho_dp_ref: 0.0
            }
        )
        .is_ok(),
        "water_conductivity_enhanced"
    );
    assert!(
        crate_api::water_melting::melting_pressure(crate_api::water_melting::IceForm::Ih, 260.0)
            .is_ok(),
        "melting_pressure"
    );
    assert!(
        crate_api::water_melting::sublimation_pressure(260.0).is_ok(),
        "sublimation_pressure"
    );
    assert!(
        crate_api::water_viscosity::water_viscosity(298.15_f64, 998.0).is_ok(),
        "water_viscosity"
    );
    assert!(
        crate_api::water_viscosity::water_viscosity_enhanced(647.35_f64, 322.0, 0.001, 0.00001)
            .is_ok(),
        "water_viscosity_enhanced"
    );
}

#[test]
fn assigned_lists_are_complete_and_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        println!("number-form generation check skipped outside the repository");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .expect("number-form checker starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn ratio_forms_accept_integer_widths_and_reject_invalid_ratios() {
    let expected = crate_api::water_viscosity(300.0_f64, 998.0).unwrap();
    assert_eq!(
        crate_api::water_viscosity_ratio(300_i32, 998_i32)
            .unwrap()
            .to_bits(),
        expected.to_bits()
    );
    assert_eq!(
        crate_api::water_viscosity_ratio(300_i64, 998_i64)
            .unwrap()
            .to_bits(),
        expected.to_bits()
    );
    assert_eq!(
        crate_api::water_viscosity_ratio(300_u32, 998_u64)
            .unwrap()
            .to_bits(),
        expected.to_bits()
    );
    assert!(crate_api::water_viscosity_ratio((1_i64, 0_i64), 998_i32).is_err());
    assert!(crate_api::water_viscosity_ratio(9_007_199_254_740_993_i64, 998_i32).is_err());
}
