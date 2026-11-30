# ANTENA — Решател за жични антени, съвместим с NEC-2 (метод на моментите), с уеб интерфейс.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последна актуализация: 2026-11-22

🌐 https://antena.chiuta.ro

## Състояние

Ранен скелет (пре-алфа): работното пространство (workspace) се компилира и тестовете минават в CI. Всяка планирана функция е отворена задача в `docs/issues/`.

## Планиран обхват

- Разбор на останалите карти на NEC-2 (CM, CE, GE, EX, FR, RP, EN) и проверка на геометрията.
- Метод на моментите за тънки жици: запълване на матрицата на импедансите и линеен решател.
- Входен импеданс на полувълнов дипол, проверен спрямо публикувани стойности.
- Диаграма на излъчване (карта RP), усилване в dBi и идеална земя по метода на огледалните образи.
- Текстов отчет в стил NEC-2 плюс JSON и WebAssembly компилация с платно за преглед на геометрията и 2D диаграмите.

Нищо от това още не е реализирано: всяка точка е отворена задача в `docs/issues/`.

## Компилиране и тестове

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Принос

Прочетете `CONTRIBUTING.md`, изберете задача с етикет `good first issue` от `docs/issues/` и отворете pull request. Никой принос не е твърде малък: ред в таблица, тест или превод също се броят.

## Независима реализация

Написано по публични спецификации и учебници; не е копиран чужд изходен код (вижте `CLEANROOM.md`).

## Лиценз

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подкрепа

Без търговия (trade-free): без проследяване, без реклами. Ако ви е полезно, можете да подкрепите автора: https://buymeacoffee.com/echo.of.the.strings
