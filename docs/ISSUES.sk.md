# ANTENA — prvých desať úloh

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · **Slovenčina** · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvorte ich na GitHube pomocou `scripts/create-issues.sh OWNER/REPO`. Úlohu si zaberiete komentárom v issue.

1. **Spracovať zvyšné karty: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Jedna funkcia na kartu, v rovnakom štýle ako `parse_gw`; testy pre správne aj poškodené karty; typ `Deck`, ktorý drží všetky karty v poradí.

2. **Validácia geometrie: dĺžka segmentu, polomer, prekríženie drôtov** — `good first issue`, `area:geometry`
   Upozorniť, keď segment presiahne λ/10 alebo polomer > segment/8 (uveďte zdroj pravidla). Vracať upozornenia, nikdy nespadnúť.

3. **Naplnenie impedančnej matice vo voľnom priestore (pulzná báza, jadro tenkého drôtu)** — `help wanted`, `area:solver`
   Zdokumentovať formuláciu s odkazmi na rovnice; jednotkovo otestovať symetriu a ručne vypočítaný prípad dvoch segmentov.

4. **Riešenie lineárnej sústavy (vlastný rozklad LU s čiastočným pivotovaním alebo permisívny crate)** — `help wanted`, `area:solver`
   Komplexné matice; ochrana podľa čísla podmienenosti; test na známej komplexnej sústave 3×3.

5. **Vstupná impedancia polvlnného dipólu: overenie voči publikovaným hodnotám** — `help wanted`, `tests`, `area:solver`
   Tenký dipól, 21 segmentov: reálna časť ≈ 73 Ω ± tolerancia, ktorá je uvedená a odôvodnená; uveďte referenciu.

6. **Vyžarovací diagram (karta RP): vzdialené pole, zisk v dBi** — `help wanted`, `area:solver`
   Prechod azimutom/elevačným uhlom; porovnať tvar diagramu dipólu s analytickým.

7. **Dokonalá zem metódou zrkadlenia** — `help wanted`, `area:ground`
   Vertikálny monopól nad dokonalou zemou ≈ 36 Ω; zem podľa Sommerfelda/Nortona ako neskoršie issue.

8. **Výstup: textová správa v štýle NEC-2 a JSON** — `good first issue`, `area:output`
   Stabilná schéma JSON v `docs/`; testy so zlatými súbormi (golden-file).

9. **Zostavenie pre WebAssembly a prehliadač na canvase pre geometriu a 2D diagramy** — `help wanted`, `area:wasm`
   Statická stránka v `docs/demo/`; vložíte deck a uvidíte drôty a diagram.

10. **Kontaktovať Open Research Institute ohľadom Arcanum: zdieľané testovacie modely a licencie** — `help wanted`, `docs`
   Otvoriť diskusiu upstream, výsledok zhrnúť v `docs/COORDINATION.md` (čo sa zdieľa, čo zostáva oddelené).
