# Принос — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · **Български** · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Благодарим за помощта. ANTENA е независимо реализиран проект: не копирайте код, ресурси или текст от други инструменти; работете по публични спецификации, учебници и наблюдавано поведение и посочете кой източник сте използвали (вж. `CLEANROOM.md`).

1. Изберете задача от `docs/issues/` (или съответната ѝ задача в GitHub) и напишете в коментар, че я поемате. Задачите с етикет `good first issue` не изискват предварително познаване на проекта.
2. Компилирайте и тествайте: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Добавете тест за всяко поведение, което добавяте или поправяте. Тестовете не бива да изискват достъп до мрежата или частни файлове; изграждайте примерните данни в самия тест.
4. Парсерите и всичко, което чете недоверен вход, никога не бива да паникьосват: връщайте грешка.
5. Добавете по един ред в таблицата за произход в `CLEANROOM.md` за всеки нов модул (кой публичен източник следва).
6. Отбелязвайте видимите за потребителя промени в `CHANGELOG.md`. Документацията следва конвейера на README на осем езика (английски, румънски, френски, италиански, испански, португалски, немски, унгарски); поправка в превод е добре дошъл принос.
7. Комити: кратко заглавие в повелително наклонение, с подпис (`git commit -s`, Developer Certificate of Origin). Проблеми със сигурността: вж. `SECURITY.md` (поверително, не в публична задача).
