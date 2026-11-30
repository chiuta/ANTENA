# ANTENA — solutor antennarum filarium cum NEC-2 congruens (methodus momentorum) cum interfacie in navigatro.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

Versio: 0.1.0-alpha.1 · Ultimo renovatum: 22 Novembris 2026

🌐 https://antena.chiuta.ro

## Status

Primum skeleton (ante-alpha): spatium operis aedificatur et probationes in CI transeunt. Omnis functio destinata est munus apertum in `docs/issues/`.

## Ambitus destinatus

- Analysis reliquarum chartarum NEC-2 (CM, CE, GE, EX, FR, RP, EN) et validatio geometriae.
- Methodus momentorum pro filis tenuibus: impletio matricis impedantiarum et solutor linearis.
- Impedantia introitus dipoli semiundalis cum valoribus editis comparata.
- Figura radiationis (charta RP), lucrum in dBi, et terra perfecta per methodum imaginum.
- Relatio textualis more NEC-2 una cum JSON, et aedificatio WebAssembly cum spectatore canvas pro geometria et figuris 2D.

Nihil horum nondum perfectum est: unaquaeque res est munus apertum in `docs/issues/`.

## Aedificatio et probatio

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Contribuere

Lege `CONTRIBUTING.md`, elige munus notatum `good first issue` ex `docs/issues/` et aperi pull request. Nulla collatio nimis parva est: versus tabulae, probatio vel translatio numeratur.

## Exsecutio independens

Ex specificationibus publicis et libris scholasticis scripta; nullus codex fontis alienus exscriptus est (vide `CLEANROOM.md`).

## Licentia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subsidium

Trade-free: sine vestigatione, sine publicitate. Si tibi utile est, auctorem iuvare potes: https://buymeacoffee.com/echo.of.the.strings
