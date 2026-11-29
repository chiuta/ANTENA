# Jurnal de modificări

[English](CHANGELOG.md) · **Română** · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Nelansat]

### Modificat
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY și CLEANROOM sunt acum documente complete, într-o singură limbă, în toate cele opt limbi (înainte erau bilingve engleză/română).
- README în engleză, română, franceză, italiană, spaniolă, portugheză, germană și maghiară: secțiune nouă „Domeniu planificat” (derivată din `docs/issues/`) și date ISO.

### Adăugat
- Model analitic de referință (`antena-core::array`): dipoli cu curent sinusoidal, matrice de impedanțe prin metoda EMF indusă, elemente parazite, câmp îndepărtat, directivitate; funcțiile Si/Ci și un rezolvitor liniar complex. Validat față de dipolul clasic (73 + j42,5 ohmi, 2,15 dBi, 78 de grade), impedanța mutuală în formă închisă și un bilanț energetic (`docs/VALIDATION.md`).
- `antena example dipole|yagi3|jpole MHZ [--svg FIȘIER]`: dimensiuni, impedanță, directivitate, raport față-spate și diagrame polare în planurile E/H (SVG).
- Schelet de workspace (0.1.0-alpha.1): `antena-core` cu un modul de pornire testat, `antena-cli`, CI, documente pentru contribuitori și primele zece sarcini (`docs/issues/`).
