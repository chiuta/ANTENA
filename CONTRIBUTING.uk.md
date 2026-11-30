# Участь у проєкті — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · **Українська** · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Дякуємо за допомогу. ANTENA — це незалежно реалізований проєкт: не копіюйте код, ресурси чи текст з інших інструментів; працюйте з публічних специфікацій, підручників і спостережуваної поведінки та вказуйте, яким джерелом ви скористалися (див. `CLEANROOM.md`).

1. Виберіть завдання з `docs/issues/` (або відповідне issue на GitHub) і напишіть у коментарі, що берете його. Завдання з позначкою `good first issue` не потребують попереднього знання проєкту.
2. Зберіть і протестуйте: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Додайте тест для кожної поведінки, яку ви додаєте чи виправляєте. Тестам не повинен бути потрібен мережевий доступ чи приватні файли; створюйте зразкові дані в самому тесті.
4. Парсери та все, що читає недовірені вхідні дані, ніколи не повинні панікувати: натомість повертайте помилку.
5. Додавайте один рядок до таблиці походження в `CLEANROOM.md` для кожного нового модуля (якого публічного джерела він дотримується).
6. Відзначайте зміни, видимі користувачеві, у `CHANGELOG.md`. Документація йде за конвеєром README вісьмома мовами (англійська, румунська, французька, італійська, іспанська, португальська, німецька, угорська); виправлення перекладу — бажаний внесок.
7. Коміти: коротка тема в наказовому способі, з підписом (`git commit -s`, Developer Certificate of Origin). Питання безпеки: див. `SECURITY.md` (приватно, не в публічному issue).
