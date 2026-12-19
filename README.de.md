# ANTENA — NEC-2-kompatibler Drahtantennen-Solver (Momentenmethode) mit Browser-Oberfläche.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md)

Version: 0.1.0-alpha.1 · Letzte Aktualisierung: 2026-11-14

🌐 https://antena.chiuta.ro

## Status

Frühes Grundgerüst (Pre-Alpha): Das Workspace baut, und die Tests laufen in der CI durch. Jede geplante Funktion ist eine offene Aufgabe in `docs/issues/`.

## Geplanter Umfang

- Einlesen der übrigen NEC-2-Karten (CM, CE, GE, EX, FR, RP, EN) und Geometrieprüfung.
- Momentenmethode für dünne Drähte: Füllen der Impedanzmatrix und ein linearer Löser.
- Eingangsimpedanz des Halbwellendipols, geprüft gegen veröffentlichte Werte.
- Strahlungsdiagramm (RP-Karte), Gewinn in dBi und perfekter Boden nach der Spiegelungsmethode.
- Textbericht im NEC-2-Stil plus JSON sowie ein WebAssembly-Build mit Canvas-Viewer für Geometrie und 2D-Diagramme.

Nichts davon ist bisher umgesetzt: Jeder Punkt ist eine offene Aufgabe in `docs/issues/`.

## Bauen und testen

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Mitmachen

Lies `CONTRIBUTING.md`, wähle in `docs/issues/` eine Aufgabe mit dem Label `good first issue` und öffne einen Pull Request. Kein Beitrag ist zu klein: eine Tabellenzeile, ein Test oder eine Übersetzung zählt.

## Unabhängige Implementierung

Geschrieben nach öffentlichen Spezifikationen und Lehrbüchern; es wurde kein fremder Quellcode kopiert (siehe `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualität und Sicherheit

**Lighthouse** (2026-12-18; v12.8.2; Mobilgeräte-Emulation, lokaler Server ohne Komprimierung): Leistung 97 · Barrierefreiheit 100 · Best Practices 100 · SEO 92.

Die Werte wurden auf einem lokalen Server ohne Komprimierung gemessen; auf anderen Servern können die Ergebnisse abweichen.

**Live-Qualitätsseite:** Hängen Sie `?calitate` an die Seitenadresse an (oder `#calitate` dahinter), um Score-Ringe, im eigenen Browser gemessene Leistungsprüfungen und Sicherheitsprüfungen (HTTPS, Content-Security-Policy, Cookies, Drittanbieter-Hosts und mehr) zu sehen.

- **Content-Security-Policy:** Die Seite deklariert eine strenge Richtlinie für Skripte, die weder `unsafe-inline` noch `unsafe-eval` erlaubt.
- **Keine externen Verbindungen deklariert:** Die Seite deklariert keine ausgehenden Hosts (egress: none).
- **Schwachstellen melden:** siehe `SECURITY.md`.
- **Abhängigkeits-Updates:** Dependabot ist aktiviert (`.github/dependabot.yml`).

Details zu den letzten Prüfungen (Formatierung, Linting, Tests, Abhängigkeitsprüfung) stehen in der Haupt-README.
<!-- fff:quality:end -->

## Lizenz

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Unterstützung

Trade-free: kein Tracking, keine Werbung. Wenn es dir nützt, kannst du den Autor unterstützen: https://buymeacoffee.com/echo.of.the.strings
