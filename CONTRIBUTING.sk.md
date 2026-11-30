# Prispievanie — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · **Slovenčina** · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Ďakujeme za pomoc. ANTENA je nezávisle implementovaný projekt: nekopírujte kód, zdroje ani texty z iných nástrojov; pracujte z verejných špecifikácií, učebníc a pozorovaného správania a uveďte, aký zdroj ste použili (pozri `CLEANROOM.md`).

1. Vyberte si úlohu z `docs/issues/` (alebo jej issue na GitHube) a v komentári napíšte, že ju preberáte. Úlohy označené `good first issue` nevyžadujú predchádzajúce znalosti projektu.
2. Zostavenie a testy: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Pridajte test ku každému správaniu, ktoré pridáte alebo opravíte. Testy nesmú vyžadovať prístup k sieti ani súkromné súbory; ukážkové dáta vytvorte priamo v teste.
4. Parsery a všetko, čo číta nedôveryhodný vstup, nesmie nikdy spadnúť (panic): namiesto toho vráťte chybu.
5. Za každý nový modul pridajte jeden riadok do tabuľky pôvodu v `CLEANROOM.md` (aký verejný zdroj sleduje).
6. Zmeny viditeľné pre používateľa zapíšte do `CHANGELOG.md`. Dokumentácia sleduje reťazec README v ôsmich jazykoch (angličtina, rumunčina, francúzština, taliančina, španielčina, portugalčina, nemčina, maďarčina); oprava prekladu je vítaným príspevkom.
7. Commity: krátky rozkazovací predmet, podpísané (`git commit -s`, Developer Certificate of Origin). Bezpečnostné problémy: pozri `SECURITY.md` (súkromne, nie vo verejnom issue).
