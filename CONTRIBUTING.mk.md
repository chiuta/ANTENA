# Придонесување — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · **Македонски** · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Благодариме за помошта. ANTENA е независно имплементиран проект: не копирајте код, ресурси или текст од други алатки; работете според јавни спецификации, учебници и набљудувано однесување и наведете го изворот што сте го користеле (видете `CLEANROOM.md`).

1. Изберете задача од `docs/issues/` (или од нејзината GitHub-задача) и во коментар напишете дека ја преземате. Задачите означени со `good first issue` не бараат претходно познавање на проектот.
2. Изградба и тестирање: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Додајте тест за секое однесување што го додавате или го поправате. Тестовите не смеат да бараат мрежен пристап или приватни датотеки; примероците на податоци направете ги во самиот тест.
4. Парсерите и сè што чита недоверлив влез никогаш не смеат да направат panic: наместо тоа вратете грешка.
5. Додајте по еден ред во табелата за потекло во `CLEANROOM.md` за секој нов модул (кој јавен извор го следи).
6. Забележете ги промените видливи за корисникот во `CHANGELOG.md`. Документацијата го следи README-протокот на осум јазици (англиски, романски, француски, италијански, шпански, португалски, германски, унгарски); поправката на превод е добре дојден придонес.
7. Комити: краток наслов во заповеден начин, потпишан (`git commit -s`, Developer Certificate of Origin). Безбедносни прашања: видете `SECURITY.md` (приватно, не во јавна задача).
