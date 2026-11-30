# ANTENA — решавач на жичани антени компатибилен со NEC-2 (метод на моменти) со интерфејс во прелистувач.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последно ажурирање: 22 ноември 2026

🌐 https://antena.chiuta.ro

## Состојба

Рана скелетна верзија (пред-алфа): работниот простор се гради и тестовите поминуваат во CI. Секоја планирана функција е отворена задача во `docs/issues/`.

## Планиран опсег

- Анализа на преостанатите NEC-2 картички (CM, CE, GE, EX, FR, RP, EN) и проверка на геометријата.
- Метод на моменти за тенки жици: пополнување на матрицата на импеданции и линеарен решавач.
- Влезна импеданција на полуталасен дипол проверена со објавени вредности.
- Дијаграм на зрачење (картичка RP), засилување во dBi и совршена земја по методот на слики.
- Текстуален извештај во стилот на NEC-2 плус JSON, и WebAssembly верзија со canvas прикажувач за геометрија и 2D дијаграми.

Ништо од ова сѐ уште не е имплементирано: секоја ставка е отворена задача во `docs/issues/`.

## Градење и тестирање

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Придонесете

Прочитајте го `CONTRIBUTING.md`, изберете задача означена со `good first issue` од `docs/issues/` и отворете pull request. Ниеден придонес не е премал: ред во табела, тест или превод се бројат.

## Независна имплементација

Напишано според јавни спецификации и учебници; не е копиран туѓ изворен код (видете `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддршка

Trade-free: без следење, без реклами. Ако ви е корисно, можете да го поддржите авторот: https://buymeacoffee.com/echo.of.the.strings
