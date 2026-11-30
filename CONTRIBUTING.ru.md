# Участие в разработке — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · **Русский** · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Спасибо за помощь. ANTENA — независимо реализованный проект: не копируйте код, ресурсы или текст из других инструментов; опирайтесь на открытые спецификации, учебники и наблюдаемое поведение и указывайте, каким источником вы пользовались (см. `CLEANROOM.md`).

1. Выберите задачу из `docs/issues/` (или соответствующую задачу на GitHub) и напишите в комментарии, что берёте её. Для задач с меткой `good first issue` предварительное знание проекта не требуется.
2. Сборка и тесты: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Добавляйте тест для каждого добавленного или исправленного поведения. Тестам не должны требоваться сеть или закрытые файлы; образцы данных создавайте в самом тесте.
4. Парсеры и всё, что читает недоверенный ввод, никогда не должны паниковать: возвращайте ошибку.
5. Для каждого нового модуля добавляйте одну строку в таблицу происхождения в `CLEANROOM.md` (какому открытому источнику он следует).
6. Заметные пользователю изменения отмечайте в `CHANGELOG.md`. Документация проходит через конвейер README на восьми языках (английский, румынский, французский, итальянский, испанский, португальский, немецкий, венгерский); исправление перевода — желанный вклад.
7. Коммиты: короткая тема в повелительном наклонении, с подписью (`git commit -s`, Developer Certificate of Origin). О проблемах безопасности см. `SECURITY.md` (в частном порядке, не в публичной задаче).
