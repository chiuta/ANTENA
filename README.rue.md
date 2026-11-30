# ANTENA — Розвязовач дротових антенох сполучиви з NEC-2 (метода моментох) з веб-интерфейсом.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзия: 0.1.0-alpha.1 · Остатня актуализация: 2026-11-22

🌐 https://antena.chiuta.ro

## Статус

Рани скелет (пре-алфа): роботни простор (workspace) ше будує и тести у CI преходза. Кажда планована функция є отворени задаток у `docs/issues/`.

## Планована обсяг

- Розбор остатнїх картох NEC-2 (CM, CE, GE, EX, FR, RP, EN) и провера геометриї.
- Метода моментох за тенки дроти: наполнйованє матрици импедансу и лінеарни розвязовач.
- Входни импеданс половинвалного диполу проверени з обявеними вредносцами.
- Дияграма жарйованя (карта RP), здобуток у dBi и ідеална земля з методу одзеркаловаюци.
- Текстуални звит у стилу NEC-2 плюс JSON и WebAssembly збудова з платном за позерованє геометриї и 2D дияграм.

Нич з того ище нє реализоване: кажда точка є отворени задаток у `docs/issues/`.

## Будованє и тестованє

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Участь

Прочитайце `CONTRIBUTING.md`, виберице задаток з означеньом `good first issue` з `docs/issues/` и отвориц pull request. Никаки приспевок нє є премали: ряд табелї, тест або превод тиж ше числи.

## Независна реализация

Написане по явних спецификацийох и учебнїкох; нїяки зводни код третих особох нє ше копирує (позрице `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подпера

Без торговини (trade-free): без праценя, без реклами. Єли вам є то хасновите, можеце подперц автора: https://buymeacoffee.com/echo.of.the.strings
