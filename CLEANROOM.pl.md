# Pochodzenie ANTENA i procedura niezależnej implementacji

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · **Polski** · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA jest **niezależnie zaimplementowany na podstawie publicznych specyfikacji, norm i podręczników. Nie skopiowano żadnego kodu źródłowego stron trzecich.** Ten plik opisuje, co zostało zrobione; jest to dyscyplina inżynierska, która pozwala audytować pochodzenie kodu — nie porada prawna ani ścisła gwarancja „clean room” (nie istnieje odrębny zespół od specyfikacji).

## Zasady
1. **Dozwolone źródła:** publiczne normy i specyfikacje, podręczniki i recenzowane artykuły naukowe, publiczna dokumentacja oraz *widoczne dla użytkownika* zachowanie innych narzędzi.
2. **Zakazane źródła:** zdekompilowany lub wyciekły kod, pakiety SDK objęte ograniczeniami EULA, inżynieria wsteczna zastrzeżonych formatów, tabele, nazwy, napisy interfejsu lub przykładowe treści wygenerowane przez inne narzędzia.
3. **Pochodzenie każdego modułu:** wskaż publiczne źródło w komentarzu dokumentacyjnym modułu i dodaj wiersz do poniższej tabeli.
4. **Zależności:** wyłącznie licencje permisywne (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` egzekwuje listę z `deny.toml`.
5. **Własne nazwy i schematy** dla wszystkiego, co nie ma publicznej normy.
6. **Projekty pokrewne** są wymienione w `docs/LANDSCAPE.md`; czytanie ich *dokumentacji* w celu określenia zakresu jest w porządku, kopiowanie ich kodu — nie. Jeśli możesz ponownie zaimplementować dany projekt, sprawdź jego licencję, zanim w ogóle zajrzysz do jego kodu źródłowego.

## Informacja o pomocy AI
Początkowy szkielet i jego moduł startowy zostały napisane z użyciem modelu AI (Claude, Anthropic). Autor nie ma kontroli nad jego danymi treningowymi; kod został napisany na podstawie publicznych źródeł wymienionych poniżej. Recenzent, który potrzebuje silniejszych gwarancji, powinien traktować to jako niezależną implementację z udokumentowanym ryzykiem szczątkowym.

## Rejestr pochodzenia
| Moduł | Podstawa (publiczna) | Uwagi |
|---|---|---|
| karta GW, funkcje pomocnicze długości fali | dokumentacja NEC-2 (LLNL, publiczna) i elementarna fizyka |  |
