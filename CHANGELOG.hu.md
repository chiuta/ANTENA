# Változásnapló

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · **Magyar**

Formátum: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Kiadatlan]

## [0.1.0-alpha.2] - 2026-12-26

### Hozzáadva
- `antena check-update`: megkérdezi az `api.github.com`-tól, van-e újabb verzió. Csak akkor fut, ha beírják, előre megmondja, melyik kiszolgálóhoz kapcsolódik, és semmit sem tölt le és nem telepít. A rendszer `curl` programját használja; a `antena-core` továbbra sem használ hálózatot.

### Módosítva
- Közzétett oldal: kanonikus cím, megosztási címkék (Open Graph, Twitter card), strukturált adatok (JSON-LD), referrer-szabályzat, `robots.txt` és `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Módosítva
- A CONTRIBUTING, CODE_OF_CONDUCT, SECURITY és CLEANROOM mostantól teljes, egynyelvű dokumentumok mind a nyolc nyelven (korábban angol–román kétnyelvűek voltak).
- README angolul, románul, franciául, olaszul, spanyolul, portugálul, németül és magyarul: új „Tervezett terjedelem” szakasz (a `docs/issues/` alapján) és ISO-dátumok.

### Hozzáadva
- Workspace-váz (0.1.0-alpha.1): `antena-core` egy tesztelt kezdőmodullal, `antena-cli`, CI, közreműködői dokumentumok és az első tíz feladat (`docs/issues/`).
