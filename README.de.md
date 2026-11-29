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

## Klassische Beispiele (analytisches Referenzmodell)

`antena example dipole|yagi3|jpole MHZ [--svg DATEI]` gibt Maße, Eingangsimpedanz, Richtfaktor und Vor-Rück-Verhältnis aus und schreibt die Polardiagramme der E- und H-Ebene als SVG. Das Modell (Dipole mit sinusförmigem Strom, Methode der induzierten EMK) wird in den Tests mit bekannten analytischen Ergebnissen geprüft; `docs/VALIDATION.md` nennt, was validiert ist und was nicht.

## Bauen und testen

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
cargo run -p antena-cli -- example yagi3 144 --svg yagi3.svg
```

## Mitmachen

Lies `CONTRIBUTING.md`, wähle in `docs/issues/` eine Aufgabe mit dem Label `good first issue` und öffne einen Pull Request. Kein Beitrag ist zu klein: eine Tabellenzeile, ein Test oder eine Übersetzung zählt.

## Unabhängige Implementierung

Geschrieben nach öffentlichen Spezifikationen und Lehrbüchern; es wurde kein fremder Quellcode kopiert (siehe `CLEANROOM.md`).

## Lizenz

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Unterstützung

Trade-free: kein Tracking, keine Werbung. Wenn es dir nützt, kannst du den Autor unterstützen: https://buymeacoffee.com/echo.of.the.strings
