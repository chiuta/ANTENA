# ANTENA — prvih deset zadataka

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Izradite ih na GitHubu pomoću `scripts/create-issues.sh OWNER/REPO`. Komentirajte issue da biste ga preuzeli.

1. **Parsirati preostale kartice: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Jedna funkcija po kartici, u istom stilu kao `parse_gw`; testovi za ispravne i neispravne kartice; tip `Deck` koji drži sve kartice redom.

2. **Provjera geometrije: duljina segmenta, polumjer, sjecišta žica** — `good first issue`, `area:geometry`
   Upozoriti kad segment prelazi λ/10 ili polumjer > segment/8 (navesti izvor pravila). Vraćati upozorenja, nikad ne paničariti.

3. **Popunjavanje matrice impedancije u slobodnom prostoru (pulsna baza, jezgra tanke žice)** — `help wanted`, `area:solver`
   Dokumentirati formulaciju s referencama na jednadžbe; jedinični test simetrije i ručno izračunat slučaj s dva segmenta.

4. **Linearno rješavanje (vlastiti LU s djelomičnim pivotiranjem ili permisivni crate)** — `help wanted`, `area:solver`
   Kompleksne matrice; zaštita po broju uvjetovanosti; test na poznatom kompleksnom sustavu 3×3.

5. **Ulazna impedancija poluvalnog dipola: validacija prema objavljenim vrijednostima** — `help wanted`, `tests`, `area:solver`
   Tanki dipol, 21 segment: realni dio ≈ 73 Ω ± navedena i obrazložena tolerancija; navesti referencu.

6. **Dijagram zračenja (kartica RP): daleko polje, dobitak u dBi** — `help wanted`, `area:solver`
   Pomak po azimutu/elevaciji; usporediti oblik dijagrama dipola s analitičkim.

7. **Savršeno tlo metodom likova** — `help wanted`, `area:ground`
   Vertikalni monopol iznad savršenog tla ≈ 36 Ω; Sommerfeldovo/Nortonovo tlo kao kasniji issue.

8. **Izlaz: tekstualno izvješće u stilu NEC-2 i JSON** — `good first issue`, `area:output`
   Stabilna JSON shema u `docs/`; testovi sa zlatnim datotekama (golden-file).

9. **WebAssembly izgradnja i canvas preglednik za geometriju i 2D dijagrame** — `help wanted`, `area:wasm`
   Statična stranica u `docs/demo/`; zalijepite deck, vidite žice i dijagram.

10. **Kontaktirati Open Research Institute o Arcanumu: zajednički testni modeli i licence** — `help wanted`, `docs`
   Otvoriti raspravu u izvornom projektu, a ishod sažeti u `docs/COORDINATION.md` (što se dijeli, što ostaje odvojeno).
