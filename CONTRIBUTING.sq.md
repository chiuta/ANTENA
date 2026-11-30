# Kontribut — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · **Shqip** · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Faleminderit që ndihmoni. ANTENA është një projekt i zbatuar në mënyrë të pavarur: mos kopjoni kod, asete ose tekst nga mjete të tjera; punoni nga specifikime publike, tekste mësimore dhe sjellje e vëzhguar, dhe tregoni cilin burim keni përdorur (shihni `CLEANROOM.md`).

1. Zgjidhni një detyrë nga `docs/issues/` (ose nga issue-ja përkatëse në GitHub) dhe thoni në një koment se e merrni. Detyrat e etiketuara `good first issue` nuk kërkojnë njohuri paraprake për projektin.
2. Ndërtoni dhe testoni: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Shtoni një test për çdo sjellje që shtoni ose rregulloni. Testet nuk duhet të kenë nevojë për qasje në rrjet ose për skedarë privatë; ndërtoni të dhënat shembull brenda vetë testit.
4. Parserët dhe çdo gjë që lexon të dhëna të pabesueshme nuk duhet të bëjnë kurrë panic: ktheni një gabim.
5. Shtoni një rresht në tabelën e prejardhjes në `CLEANROOM.md` për çdo modul të ri (cilin burim publik ndjek).
6. Shënoni ndryshimet e dukshme për përdoruesin në `CHANGELOG.md`. Dokumentacioni ndjek rrjedhën e README në tetë gjuhë (anglisht, rumanisht, frëngjisht, italisht, spanjisht, portugalisht, gjermanisht, hungarisht); një korrigjim përkthimi është kontribut i mirëpritur.
7. Commit-et: temë e shkurtër në mënyrë urdhërore, e nënshkruar (`git commit -s`, Developer Certificate of Origin). Çështjet e sigurisë: shihni `SECURITY.md` (privatisht, jo në një issue publik).
