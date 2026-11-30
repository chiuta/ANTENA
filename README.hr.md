# ANTENA — Rješavač žičanih antena kompatibilan s NEC-2 (metoda momenata) s web sučeljem.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzija: 0.1.0-alpha.1 · Zadnje ažurirano: 2026-11-22

🌐 https://antena.chiuta.ro

## Stanje

Rani kostur (pre-alfa): radni prostor (workspace) se gradi, a testovi prolaze u CI-ju. Svaka planirana značajka otvoreni je zadatak u `docs/issues/`.

## Planirani opseg

- Parsiranje preostalih NEC-2 kartica (CM, CE, GE, EX, FR, RP, EN) i provjera geometrije.
- Metoda momenata za tanke žice: popunjavanje matrice impedancija i linearni rješavač.
- Ulazna impedancija poluvalnog dipola provjerena prema objavljenim vrijednostima.
- Dijagram zračenja (RP kartica), dobitak u dBi i savršeno tlo metodom zrcaljenja.
- Tekstualno izvješće u stilu NEC-2 plus JSON te WebAssembly izgradnja s platnenim prikazom geometrije i 2D dijagrama.

Ništa od ovoga još nije implementirano: svaka stavka otvoreni je zadatak u `docs/issues/`.

## Izgradnja i testiranje

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Doprinos

Pročitajte `CONTRIBUTING.md`, odaberite zadatak s oznakom `good first issue` iz `docs/issues/` i otvorite pull request. Nijedan doprinos nije premalen: redak tablice, test ili prijevod se računa.

## Neovisna implementacija

Napisano prema javnim specifikacijama i udžbenicima; ne kopira se nikakav izvorni kod trećih strana (vidi `CLEANROOM.md`).

## Licencija

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podrška

Bez trgovine (trade-free): bez praćenja, bez oglasa. Ako vam je korisno, možete podržati autora: https://buymeacoffee.com/echo.of.the.strings
