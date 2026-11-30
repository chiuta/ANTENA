# Допринос — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · **Српски** · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Хвала што помажете. ANTENA је независно имплементиран пројекат: не копирајте код, ресурсе или текст из других алата; радите на основу јавних спецификација, уџбеника и посматраног понашања и наведите који сте извор користили (видети `CLEANROOM.md`).

1. Изаберите задатак из `docs/issues/` (или његов GitHub issue) и у коментару реците да га преузимате. За задатке означене са `good first issue` није потребно претходно познавање пројекта.
2. Изградња и тестирање: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Додајте тест за свако понашање које додајете или поправљате. Тестови не смеју да захтевају приступ мрежи или приватне датотеке; пробне податке направите у самом тесту.
4. Парсери и све што чита непоуздане улазе никада не смеју да паничу: уместо тога вратите грешку.
5. Додајте по један ред у табелу порекла у `CLEANROOM.md` за сваки нови модул (који јавни извор прати).
6. Промене видљиве кориснику забележите у `CHANGELOG.md`. Документација прати README процес на осам језика (енглески, румунски, француски, италијански, шпански, португалски, немачки, мађарски); исправка превода је добродошао допринос.
7. Комитови: кратак наредбени предмет, потписани (`git commit -s`, Developer Certificate of Origin). Безбедносна питања: видети `SECURITY.md` (приватно, не у јавном проблему).
