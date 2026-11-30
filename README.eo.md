# ANTENA — drataĵanten-solvilo kongrua kun NEC-2 (momentmetodo) kun retumila fasado.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0-alpha.1 · Laste ĝisdatigita: 2026-11-22

🌐 https://antena.chiuta.ro

## Stato

Frua skeleto (antaŭ-alfa): la laborspaco konstruiĝas kaj la testoj sukcesas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- Analizo de la ceteraj NEC-2-kartoj (CM, CE, GE, EX, FR, RP, EN) kaj validigo de geometrio.
- Momentmetodo por maldikaj dratoj: plenigo de la impedanca matrico kaj lineara solvilo.
- Enira impedanco de duononda dipolo kontrolita kontraŭ publikigitaj valoroj.
- Radiadmodelo (karto RP), gajno en dBi, kaj perfekta grundo per la bildmetodo.
- Teksta raporto laŭ stilo de NEC-2 plus JSON, kaj WebAssembly-konstruo kun canvas-vidilo por geometrio kaj 2D-modeloj.

Nenio el tio estas ankoraŭ realigita: ĉiu ero estas malferma tasko en `docs/issues/`.

## Konstruo kaj testado

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Kontribui

Legu `CONTRIBUTING.md`, elektu taskon markitan `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: tabellinio, testo aŭ traduko validas.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fremda fontkodo estas kopiita (vidu `CLEANROOM.md`).

## Permesilo

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Trade-free: sen spurado, sen reklamoj. Se ĝi utilas al vi, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings
