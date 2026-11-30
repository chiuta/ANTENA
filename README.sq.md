# ANTENA — zgjidhës antenash me tela, i përputhshëm me NEC-2 (metoda e momenteve), me ndërfaqe në shfletues.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0-alpha.1 · Përditësuar së fundi: 22 nëntor 2026

🌐 https://antena.chiuta.ro

## Gjendja

Skelet i hershëm (para-alfa): hapësira e punës ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur te `docs/issues/`.

## Fusha e planifikuar

- Analizimi i kartave të mbetura NEC-2 (CM, CE, GE, EX, FR, RP, EN) dhe vlerësimi i gjeometrisë.
- Metoda e momenteve për tela të hollë: mbushja e matricës së impedancave dhe një zgjidhës linear.
- Impedanca hyrëse e dipolit gjysmëvalor e krahasuar me vlerat e publikuara.
- Diagrama e rrezatimit (karta RP), përfitimi në dBi dhe toka e përkryer me metodën e imazhit.
- Raport tekstual në stilin NEC-2 plus JSON, dhe një ndërtim WebAssembly me shikues canvas për gjeometrinë dhe diagramat 2D.

Asnjëra nga këto nuk është zbatuar ende: çdo pikë është një detyrë e hapur te `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Kontribuo

Lexo `CONTRIBUTING.md`, zgjidh një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hap një pull request. Asnjë kontribut nuk është shumë i vogël: një rresht tabele, një test ose një përkthim llogaritet.

## Zbatim i pavarur

Shkruar nga specifikime publike dhe tekste mësimore; nuk është kopjuar asnjë kod burimor i palëve të treta (shih `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetje

Trade-free: pa gjurmim, pa reklama. Nëse të vlen, mund ta mbështesësh autorin: https://buymeacoffee.com/echo.of.the.strings
