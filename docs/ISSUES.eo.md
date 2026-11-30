# ANTENA — la unuaj dek taskoj

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · **Esperanto** · [Latina](ISSUES.la.md)

Kreu ilin en GitHub per `scripts/create-issues.sh OWNER/REPO`. Komentu en problemo por postuli ĝin.

1. **Analizu la ceterajn kartojn: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Unu funkcio por karto, en la sama stilo kiel `parse_gw`; testoj por bonaj kaj misformitaj kartoj; tipo `Deck`, kiu tenas ĉiujn kartojn laŭorde.

2. **Validigo de geometrio: segmenta longo, radiuso, drataj intersekcoj** — `good first issue`, `area:geometry`
   Avertu, kiam segmento superas λ/10 aŭ radiuso > segmento/8 (citu la fonton de la regulo). Redonu avertojn, neniam panikiĝu.

3. **Plenigo de la impedanca matrico en libera spaco (pulsa bazo, maldika-drata kerno)** — `help wanted`, `area:solver`
   Dokumentu la formuladon kun ekvaciaj referencoj; unuo-testu simetrion kaj duosegmentan kazon permane.

4. **Lineara solvo (propra LU kun parta pivotado aŭ permesema kesto)** — `help wanted`, `area:solver`
   Kompleksaj matricoj; gardo de kondiĉnombro; testo kontraŭ konata kompleksa 3×3-sistemo.

5. **Enira impedanco de duononda dipolo: validigo kontraŭ publikigitaj valoroj** — `help wanted`, `tests`, `area:solver`
   Maldika dipolo, 21 segmentoj: reela parto ≈ 73 Ω ± toleremo, deklarita kaj pravigita; citu la referencon.

6. **Radiada diagramo (karto RP): malproksima kampo, gajno en dBi** — `help wanted`, `area:solver`
   Balaado de azimuto/alteco; komparu la formon de la dipola diagramo kun la analiza.

7. **Perfekta grundo per la bildmetodo** — `help wanted`, `area:ground`
   Vertikala monopolo super perfekta grundo ≈ 36 Ω; grundo laŭ Sommerfeld/Norton kiel posta problemo.

8. **Eligo: teksta raporto laŭ NEC-2-stilo kaj JSON** — `good first issue`, `area:output`
   Stabila JSON-skemo en `docs/`; testoj kun oraj dosieroj (golden-file).

9. **WebAssembly-konstruo kaj kanvasa spektilo por geometrio kaj 2D-diagramoj** — `help wanted`, `area:wasm`
   Senmova paĝo sub `docs/demo/`; algluu deck-on, vidu la dratojn kaj la diagramon.

10. **Kontaktu Open Research Institute pri Arcanum: komunaj testmodeloj kaj licencoj** — `help wanted`, `docs`
   Malfermu diskuton en la fonta projekto, resumu la rezulton en `docs/COORDINATION.md` (kio estas komuna, kio restas aparta).
