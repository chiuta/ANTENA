# Współtworzenie — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · **Polski** · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Dziękujemy za pomoc. ANTENA jest projektem implementowanym niezależnie: nie kopiuj kodu, zasobów ani tekstów z innych narzędzi; pracuj na podstawie publicznych specyfikacji, podręczników i obserwowanego zachowania oraz wskaż, z jakiego źródła korzystasz (zob. `CLEANROOM.md`).

1. Wybierz zadanie z `docs/issues/` (lub z odpowiadającego mu zgłoszenia na GitHubie) i napisz w komentarzu, że je bierzesz. Zadania oznaczone `good first issue` nie wymagają wcześniejszej znajomości projektu.
2. Zbuduj i przetestuj: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Dodaj test dla każdego zachowania, które dodajesz lub naprawiasz. Testy nie mogą wymagać dostępu do sieci ani prywatnych plików; dane przykładowe twórz w samym teście.
4. Parsery i wszystko, co czyta niezaufane dane wejściowe, nigdy nie mogą wpadać w panikę: zamiast tego zwracaj błąd.
5. Dodaj jeden wiersz do tabeli pochodzenia w `CLEANROOM.md` dla każdego nowego modułu (jakie publiczne źródło wykorzystuje).
6. Zmiany widoczne dla użytkownika odnotuj w `CHANGELOG.md`. Dokumentacja podąża za potokiem README w ośmiu językach (angielski, rumuński, francuski, włoski, hiszpański, portugalski, niemiecki, węgierski); poprawka tłumaczenia jest mile widzianym wkładem.
7. Commity: krótki temat w trybie rozkazującym, z podpisem (`git commit -s`, Developer Certificate of Origin). Problemy z bezpieczeństwem: zob. `SECURITY.md` (prywatnie, nie w publicznym zgłoszeniu).
