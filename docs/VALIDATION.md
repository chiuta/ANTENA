# Validation of the analytic reference model (`antena-core::array`)

The model: parallel, centre-fed thin dipoles with sinusoidal current, impedance matrix by the induced-EMF method (King's closed-form field integrated numerically), parasitic elements solved as short-circuited, far field and directivity by numerical integration. It is **not** the NEC-2 solver planned in `docs/ISSUES.md`; it provides published numbers that the solver must reproduce later.

| Quantity | Reference | Test result |
|---|---|---|
| Half-wave dipole self impedance | R = eta/(4 pi) Cin(2 pi), X = eta/(4 pi) Si(2 pi): 73.13 + j42.55 ohm with eta = 120 pi (Balanis, Kraus) | closed form 73.08 + j42.52 with eta = 376.73; numeric integral within 0.5 ohm (R) and 2 ohm (X) for radius 1e-4 lambda |
| Mutual impedance, side by side half-wave dipoles | closed form with Si/Ci (Balanis eq. 8-68); table value -12.5 - j29.9 ohm at 0.5 lambda | numeric integral agrees with the closed form within 0.3 ohm at 0.1 to 1 lambda; d -> 0 tends to the self impedance |
| Si, Ci | Abramowitz & Stegun table 5.1; Cin(2 pi) = 2.437653393 checked against an independent numerical integral | agreement to 1e-12 (Si, Ci at 1) and 1e-8 (Cin) |
| Half-wave dipole pattern | D = 1.641 (2.15 dBi), Rrad = 73.1 ohm, half-power beamwidth 78 degrees | numerically integrated pattern within 0.005 (D), 0.3 ohm (Rrad), half-power points at 51 and 129 degrees |
| Short dipole, full-wave dipole | D = 1.5 and D ~ 2.41 for sinusoidal current | within 0.01 and 0.03 |
| Energy balance (Yagi and a staggered pair) | power from the impedance matrix = power of the integrated far field | within 1 percent |
| Reciprocity | Z_mn = Z_nm | within 0.2 ohm |

Not validated: the three-element Yagi dimensions are illustrative (not optimised, not compared with a published design or measurements), so its gain and front-to-back numbers are model outputs, not reference values. The J-pole example only computes lengths from textbook ratios and uses the half-wave dipole pattern; the feed impedance of a J-pole is not modelled.
