# Jurnal de modificări

[English](CHANGELOG.md) · **Română** · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Nelansat]

## [0.1.0-alpha.2] - 2026-12-26

### Adăugat
- `antena check-update`: întreabă `api.github.com` dacă există o versiune mai nouă. Rulează doar când o scrii, spune dinainte ce gazdă contactează și nu descarcă și nu instalează nimic. Folosește `curl` din sistem; `antena-core` rămâne fără rețea.

### Modificat
- Pagina publicată: adresă canonică, etichete de distribuire (Open Graph, Twitter card), date structurate (JSON-LD), politică de referrer, `robots.txt` și `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Modificat
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY și CLEANROOM sunt acum documente complete, într-o singură limbă, în toate cele opt limbi (înainte erau bilingve engleză/română).
- README în engleză, română, franceză, italiană, spaniolă, portugheză, germană și maghiară: secțiune nouă „Domeniu planificat” (derivată din `docs/issues/`) și date ISO.

### Adăugat
- Schelet de workspace (0.1.0-alpha.1): `antena-core` cu un modul de pornire testat, `antena-cli`, CI, documente pentru contribuitori și primele zece sarcini (`docs/issues/`).
