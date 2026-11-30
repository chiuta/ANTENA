# ANTENA — Розв'язувач дротяних антен, сумісний з NEC-2 (метод моментів), із веб-інтерфейсом у браузері.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версія: 0.1.0-alpha.1 · Останнє оновлення: 2026-11-22

🌐 https://antena.chiuta.ro

## Стан

Ранній каркас (пре-альфа): робочий простір (workspace) збирається, а тести в CI проходять. Кожна запланована функція є відкритим завданням у `docs/issues/`.

## Запланований обсяг

- Розбір решти карток NEC-2 (CM, CE, GE, EX, FR, RP, EN) і перевірка геометрії.
- Метод моментів для тонких дротів: заповнення матриці імпедансів і лінійний розв'язувач.
- Вхідний імпеданс напівхвильового диполя, звірений з опублікованими значеннями.
- Діаграма випромінювання (картка RP), коефіцієнт підсилення в dBi та ідеальна земля методом дзеркальних зображень.
- Текстовий звіт у стилі NEC-2 плюс JSON і збірка WebAssembly із полотном для перегляду геометрії та 2D-діаграм.

Нічого з цього ще не реалізовано: кожен пункт є відкритим завданням у `docs/issues/`.

## Збірка та тестування

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Внесок

Прочитайте `CONTRIBUTING.md`, виберіть завдання з позначкою `good first issue` з `docs/issues/` і відкрийте pull request. Жоден внесок не є надто малим: рахується рядок таблиці, тест чи переклад.

## Незалежна реалізація

Написано за відкритими специфікаціями та підручниками; жодного стороннього вихідного коду не копіюється (див. `CLEANROOM.md`).

## Ліцензія

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Без торгівлі (trade-free): без стеження, без реклами. Якщо це корисно, ви можете підтримати автора: https://buymeacoffee.com/echo.of.the.strings
