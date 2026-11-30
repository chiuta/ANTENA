# ANTENA — Rodipnaskoro le tarenge-antenengo kompatibilno le NEC-2 (metoda le momentengi) le browseresko interfejsosa.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0-alpha.1 · Ankaj aktualizime: 2026-11-22

🌐 https://antena.chiuta.ro

## Stari

Phuranes skeleto (angle-alfa): o butyarno than (workspace) kerel pes thaj o testuria džan ando CI. Sako planuime funkcia si phundrado butyi ando `docs/issues/`.

## Planuimo kotor

- Genipen le aver NEC-2 kartengo (CM, CE, GE, EX, FR, RP, EN) thaj le geometriako kontrolo.
- Metoda le momentengi le cine tarenge: pherdipen le matricako le impedanceskoro thaj jekh linearno rodipnaskoro.
- Inkljipnaskoro impedanca le dipolosko le jekhe poloske vali, kontrolime le publikuime vrednostenca.
- Diagrama le radiaciaskiri (karta RP), zisko ando dBi thaj perfekto phuv la metodasa le imagjengi.
- Lil e tekstosko ando stilo NEC-2 thaj JSON, thaj jekh WebAssembly kerdipen jekh canvasosa le geometriako thaj le 2D diagramengo.

Khanči katar kava ni si ankaj kerdo: sako punkto si phundrado butyi ando `docs/issues/`.

## Kerdipen thaj testuime

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Zor

Genen o `CONTRIBUTING.md`, lel jekh butyi le semnosa `good first issue` katar o `docs/issues/` thaj phundravel jekh pull request. Nijekh zor naj but cino: ginavel pes jekh rindo ande tabela, jekh test vaj jekh traducipen.

## Nezavisno kerdipen

Ramome pe lil kola si publika specifikacie thaj siklovne lila; ni jekh kod katar aver džene naj kopirimo (dikh `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Zor

Bi bikinipnaskoro (trade-free): bi dikhipen, bi reklame. Te si tut kerdipe, šaj des zor le autoriske: https://buymeacoffee.com/echo.of.the.strings
