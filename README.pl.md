# ANTENA — Solver anten drutowych zgodny z NEC-2 (metoda momentów) z interfejsem w przeglądarce.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Wersja: 0.1.0-alpha.1 · Ostatnia aktualizacja: 2026-11-22

🌐 https://antena.chiuta.ro

## Stan

Wczesny szkielet (pre-alfa): przestrzeń robocza (workspace) się buduje, a testy przechodzą w CI. Każda planowana funkcja jest otwartym zadaniem w `docs/issues/`.

## Planowany zakres

- Parsowanie pozostałych kart NEC-2 (CM, CE, GE, EX, FR, RP, EN) i walidacja geometrii.
- Metoda momentów dla cienkich drutów: wypełnianie macierzy impedancji i solver liniowy.
- Impedancja wejściowa dipola półfalowego sprawdzona z opublikowanymi wartościami.
- Charakterystyka promieniowania (karta RP), zysk w dBi i idealna ziemia metodą obrazów lustrzanych.
- Raport tekstowy w stylu NEC-2 oraz JSON, a także kompilacja WebAssembly z podglądem na płótnie geometrii i wykresów 2D.

Nic z tego nie jest jeszcze zaimplementowane: każda pozycja jest otwartym zadaniem w `docs/issues/`.

## Budowanie i testy

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Współpraca

Przeczytaj `CONTRIBUTING.md`, wybierz zadanie z etykietą `good first issue` z `docs/issues/` i otwórz pull request. Żaden wkład nie jest za mały: liczy się wiersz tabeli, test czy tłumaczenie.

## Niezależna implementacja

Napisane na podstawie publicznych specyfikacji i podręczników; nie kopiuje się żadnego kodu źródłowego osób trzecich (zob. `CLEANROOM.md`).

## Licencja

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Wsparcie

Bez handlu (trade-free): bez śledzenia, bez reklam. Jeśli jest to przydatne, możesz wesprzeć autora: https://buymeacoffee.com/echo.of.the.strings
