# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Added
- Analytic reference model (`antena-core::array`): sinusoidal-current dipoles with induced-EMF impedance matrix, parasitic elements, far field, directivity; Si/Ci functions and a complex linear solver. Validated against the classic dipole (73 + j42.5 ohm, 2.15 dBi, 78 degrees), the closed-form mutual impedance and an energy balance (`docs/VALIDATION.md`).
- `antena example dipole|yagi3|jpole MHZ [--svg FILE]`: dimensions, impedance, directivity, front-to-back and E/H-plane polar diagrams (SVG).
- Workspace skeleton (0.1.0-alpha.1): `antena-core` with a tested starting module, `antena-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).
