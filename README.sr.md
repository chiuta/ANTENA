# ANTENA — Решавач жичаних антена компатибилан са NEC-2 (метода момената) са интерфејсом у прегледачу.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 2026-11-22

🌐 https://antena.chiuta.ro

## Стање

Рани костур (пре-алфа): радни простор (workspace) се гради, а тестови пролазе у CI-ју. Свака планирана функција је отворен задатак у `docs/issues/`.

## Планирани обим

- Парсирање преосталих NEC-2 картица (CM, CE, GE, EX, FR, RP, EN) и провера геометрије.
- Метода момената за танке жице: попуњавање матрице импеданси и линеарни решавач.
- Улазна импеданса полуталасног дипола проверена према објављеним вредностима.
- Дијаграм зрачења (RP картица), појачање у dBi и савршено тло методом лика.
- Текстуални извештај у стилу NEC-2 уз JSON и WebAssembly верзија са платном за приказ геометрије и 2D дијаграма.

Ништа од овога још није имплементирано: свака ставка је отворен задатак у `docs/issues/`.

## Изградња и тестирање

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Допринос

Прочитајте `CONTRIBUTING.md`, изаберите задатак са ознаком `good first issue` из `docs/issues/` и отворите pull request. Ниједан допринос није премали: рачуна се ред табеле, тест или превод.

## Независна имплементација

Написано према јавним спецификацијама и уџбеницима; не копира се никакав изворни код трећих страна (в. `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Без трговине (trade-free): без праћења, без реклама. Ако вам је корисно, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings
