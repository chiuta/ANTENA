# ANTENA — dhjetë detyrat e para

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · **Shqip** · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Krijoni ato në GitHub me `scripts/create-issues.sh OWNER/REPO`. Komentoni në një issue për ta marrë.

1. **Parsimi i kartave të mbetura: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Një funksion për kartë, në të njëjtin stil si `parse_gw`; teste për karta të mira dhe të gabuara; një tip `Deck` që mban të gjitha kartat sipas radhës.

2. **Validimi i gjeometrisë: gjatësia e segmentit, rrezja, prerjet e telave** — `good first issue`, `area:geometry`
   Lëshoni paralajmërim kur një segment kalon λ/10 ose rrezja > segmenti/8 (citoni burimin e rregullit). Ktheni paralajmërime, kurrë panic.

3. **Mbushja e matricës së impedancës në hapësirë të lirë (bazë impulsi, bërthamë teli të hollë)** — `help wanted`, `area:solver`
   Dokumentoni formulimin me referenca ekuacionesh; testoni njësi simetrinë dhe një rast me dy segmente me dorë.

4. **Zgjidhja lineare (LU e vet me pivotim të pjesshëm ose një crate lejues)** — `help wanted`, `area:solver`
   Matrica komplekse; mbrojtje nga numri i kushtëzimit; test kundrejt një sistemi të njohur kompleks 3×3.

5. **Impedanca hyrëse e dipolit gjysmëvalor: validim kundrejt vlerave të publikuara** — `help wanted`, `tests`, `area:solver`
   Dipol i hollë, 21 segmente: pjesa reale ≈ 73 Ω ± toleranca e deklaruar dhe e justifikuar; citoni referencën.

6. **Diagrama e rrezatimit (karta RP): fusha e largët, përfitimi në dBi** — `help wanted`, `area:solver`
   Skanim azimuti/elevacioni; krahasoni formën e diagramës së dipolit me atë analitike.

7. **Tokë e përsosur me metodën e imazhit** — `help wanted`, `area:ground`
   Monopol vertikal mbi tokë të përsosur ≈ 36 Ω; toka Sommerfeld/Norton si issue i mëvonshëm.

8. **Dalja: raport teksti në stilin NEC-2 dhe JSON** — `good first issue`, `area:output`
   Skemë JSON e qëndrueshme në `docs/`; teste me skedarë golden.

9. **Ndërtim WebAssembly dhe një shikues canvas për gjeometrinë dhe diagramat 2D** — `help wanted`, `area:wasm`
   Faqe statike nën `docs/demo/`; ngjitni një deck, shihni telat dhe diagramën.

10. **Kontaktoni Open Research Institute për Arcanum: modele testimi dhe licenca të përbashkëta** — `help wanted`, `docs`
   Hapni një diskutim në upstream, përmblidhni rezultatin në `docs/COORDINATION.md` (çfarë ndahet, çfarë mbetet e veçantë).
