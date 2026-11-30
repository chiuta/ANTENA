# ANTENA — pierwsze dziesięć zadań

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · **Polski** · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Utwórz je na GitHubie poleceniem `scripts/create-issues.sh OWNER/REPO`. Aby zająć zadanie, skomentuj zgłoszenie.

1. **Parsowanie pozostałych kart: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Jedna funkcja na kartę, w stylu `parse_gw`; testy dla kart poprawnych i błędnych; typ `Deck` przechowujący wszystkie karty w kolejności.

2. **Walidacja geometrii: długość segmentu, promień, przecięcia przewodów** — `good first issue`, `area:geometry`
   Ostrzegaj, gdy segment przekracza λ/10 lub promień > segment/8 (podaj źródło reguły). Zwracaj ostrzeżenia, nigdy nie wpadaj w panikę.

3. **Wypełnianie macierzy impedancji w wolnej przestrzeni (baza impulsowa, jądro cienkiego przewodu)** — `help wanted`, `area:solver`
   Udokumentuj sformułowanie z odwołaniami do równań; przetestuj symetrię oraz ręcznie przypadek dwóch segmentów.

4. **Rozwiązywanie układu liniowego (własny rozkład LU z częściowym wyborem elementu głównego lub crate o licencji permisywnej)** — `help wanted`, `area:solver`
   Macierze zespolone; zabezpieczenie według współczynnika uwarunkowania; test na znanym zespolonym układzie 3×3.

5. **Impedancja wejściowa dipola półfalowego: walidacja względem opublikowanych wartości** — `help wanted`, `tests`, `area:solver`
   Cienki dipol, 21 segmentów: część rzeczywista ≈ 73 Ω ± tolerancja podana i uzasadniona; zacytuj źródło.

6. **Charakterystyka promieniowania (karta RP): pole dalekie, zysk w dBi** — `help wanted`, `area:solver`
   Przemiatanie azymutu/elewacji; porównaj kształt charakterystyki dipola z analitycznym.

7. **Idealna ziemia metodą obrazów** — `help wanted`, `area:ground`
   Monopol pionowy nad idealną ziemią ≈ 36 Ω; ziemia Sommerfelda/Nortona jako późniejsze zadanie.

8. **Wyjście: raport tekstowy w stylu NEC-2 i JSON** — `good first issue`, `area:output`
   Stabilny schemat JSON w `docs/`; testy z plikami wzorcowymi.

9. **Kompilacja do WebAssembly i podgląd na canvas dla geometrii i charakterystyk 2D** — `help wanted`, `area:wasm`
   Strona statyczna w `docs/demo/`; wklej deck, zobacz przewody i charakterystykę.

10. **Kontakt z Open Research Institute w sprawie Arcanum: wspólne modele testowe i licencje** — `help wanted`, `docs`
   Rozpocznij dyskusję w repozytorium źródłowym, a wynik podsumuj w `docs/COORDINATION.md` (co jest wspólne, co pozostaje oddzielne).
