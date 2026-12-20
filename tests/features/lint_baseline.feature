Feature: Lint baseline for the permanent C ABI exception

  Scenario: Permanent C ABI exception keeps its baseline count
    Given the lint baseline file tools/lint/baseline.txt
    When the entry for capi/include/ricemath_helmholtz.h is read
    Then the entry counts 1

  Scenario: Permanent C ABI exception keeps its marker and reason
    Given the header capi/include/ricemath_helmholtz.h
    When struct rm_helmholtz_power_term is read
    Then it keeps its padding marker with a reason that names the ABI of capi/src/lib.rs
