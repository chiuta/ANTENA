# Änderungsprotokoll

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · **Deutsch** · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unveröffentlicht]

## [0.1.0-alpha.2] - 2026-12-26

### Hinzugefügt
- `antena check-update`: fragt bei `api.github.com` nach, ob es eine neuere Version gibt. Läuft nur, wenn man den Befehl eingibt, nennt vorher den kontaktierten Host und lädt oder installiert nichts. Nutzt das `curl` des Systems; `antena-core` bleibt ohne Netzwerkzugriff.

### Geändert
- Veröffentlichte Seite: kanonische Adresse, Tags zum Teilen (Open Graph, Twitter Card), strukturierte Daten (JSON-LD), eine Referrer-Richtlinie, `robots.txt` und `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Geändert
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY und CLEANROOM sind jetzt vollständige, einsprachige Dokumente in allen acht Sprachen (sie waren zweisprachig Englisch/Rumänisch).
- README auf Englisch, Rumänisch, Französisch, Italienisch, Spanisch, Portugiesisch, Deutsch und Ungarisch: neuer Abschnitt „Geplanter Umfang“ (abgeleitet aus `docs/issues/`) und ISO-Daten.

### Hinzugefügt
- Workspace-Gerüst (0.1.0-alpha.1): `antena-core` mit einem getesteten Startmodul, `antena-cli`, CI, Dokumente für Mitwirkende und die ersten zehn Aufgaben (`docs/issues/`).
