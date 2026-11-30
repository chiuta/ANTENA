# ANTENA — NEC-2 ile uyuşqan tel antena çözgüci (moment usulı), brauzer arayüzli.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versiya: 0.1.0-alpha.1 · Soñki yañartuv: 2026-11-22

🌐 https://antena.chiuta.ro

## Vaziyet

Erte iskelet (pre-alfa): çalışma alanı (workspace) quruladır ve testler CI'de keçe. Er bir planlanğan hususiyet `docs/issues/` içinde açıq bir vazifedir.

## Planlanğan çerçive

- Qalğan NEC-2 kartlarınıñ (CM, CE, GE, EX, FR, RP, EN) ayırıştırılması ve geometriyanıñ doğrulanması.
- Ince teller içün moment usulı: empedans matritsasınıñ toldurılması ve çizgili bir çözgüç.
- Yarım dalğa dipolniñ kirişüv empedansınıñ neşir etilgen deñerlerle tekşerilmesi.
- Şualanuv diagramı (RP kartı), dBi ile qazanç ve ayna usulı ile mükemmel zemin.
- NEC-2 tarzında metin raporu ve JSON, geometriya ve 2B diagramlar içün tuval körsetgiçli bir WebAssembly qurması.

Bularnıñ hiç biri daa tatbiq etilmegen: er bir madde `docs/issues/` içinde açıq bir vazifedir.

## Quruv ve test

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Hisse qoşuv

`CONTRIBUTING.md` dosyasını oqunıñ, `docs/issues/` içinden `good first issue` etiketli bir vazife saylañız ve bir pull request açıñız. Hiç bir hisse pek kiçik degil: bir cedvel satırı, bir test yaki bir tercime de sayılır.

## Serbest tatbiq

Ammeviy şartnameler ve derslik kitaplarından yazılğan; üçünci taraflarnıñ hiç bir menba kodu kopiyalanmay (bk. `CLEANROOM.md`).

## Lisenziya

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Ticaretsiz (trade-free): közetüv yoq, reklama yoq. Faydalı olsa, müelifni destekley bilesiñiz: https://buymeacoffee.com/echo.of.the.strings
