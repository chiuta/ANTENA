# Doprinos — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · **Hrvatski** · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Hvala na pomoći. ANTENA je neovisno implementiran projekt: nemojte kopirati kôd, resurse ni tekst iz drugih alata; radite na temelju javnih specifikacija, udžbenika i opaženog ponašanja te navedite koji ste izvor koristili (vidi `CLEANROOM.md`).

1. Odaberite zadatak iz `docs/issues/` (ili njegov GitHub issue) i komentarom navedite da ga preuzimate. Zadaci označeni s `good first issue` ne zahtijevaju prethodno poznavanje projekta.
2. Izgradnja i testiranje: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Dodajte test za svako ponašanje koje dodate ili ispravite. Testovi ne smiju trebati pristup mreži ni privatne datoteke; uzorke podataka izradite u samom testu.
4. Parseri i sve što čita nepouzdani ulaz nikada ne smiju paničariti (panic): umjesto toga vratite grešku.
5. Za svaki novi modul dodajte jedan redak u tablicu podrijetla u `CLEANROOM.md` (koji javni izvor slijedi).
6. Promjene vidljive korisnicima zabilježite u `CHANGELOG.md`. Dokumentacija slijedi README tijek na osam jezika (engleski, rumunjski, francuski, talijanski, španjolski, portugalski, njemački, mađarski); ispravak prijevoda je dobrodošao doprinos.
7. Commitovi: kratak imperativni naslov, potpisani (`git commit -s`, Developer Certificate of Origin). Sigurnosni problemi: vidi `SECURITY.md` (privatno, ne u javnom issueu).
