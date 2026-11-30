# ANTENA — prima decem munera

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · **Latina**

Crea ea in GitHub per `scripts/create-issues.sh OWNER/REPO`. In quaestione commentare ut eam suscipias.

1. **Reliquas chartas analyza: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Una functio per chartam, eodem stilo ac `parse_gw`; probationes pro chartis rectis et malformatis; typus `Deck` omnes chartas ordine tenens.

2. **Validatio geometriae: longitudo segmenti, radius, intersectiones filorum** — `good first issue`, `area:geometry`
   Moneto cum segmentum λ/10 excedit vel radius > segmentum/8 (fontem regulae cita). Monitiones redde, numquam «panic».

3. **Repletio matricis impedantiae in spatio libero (basis pulsualis, nucleus fili tenuis)** — `help wanted`, `area:solver`
   Formulationem cum referentiis aequationum documenta; symmetriam et casum duorum segmentorum manu probatione unitaria proba.

4. **Solutio linearis (LU proprium cum pivotatione partiali vel crate permissivum)** — `help wanted`, `area:solver`
   Matrices complexae; custodia numeri condicionis; proba contra systema complexum 3×3 notum.

5. **Impedantia introitus dipoli semiundae: cum valoribus editis valida** — `help wanted`, `tests`, `area:solver`
   Dipolus tenuis, 21 segmenta: pars realis ≈ 73 Ω ± tolerantia declarata et iustificata; referentiam cita.

6. **Exemplar radiationis (charta RP): campus longinquus, lucrum in dBi** — `help wanted`, `area:solver`
   Peragratio azimuthi/elevationis; formam exemplaris dipoli cum analytica compara.

7. **Terra perfecta methodo imaginum** — `help wanted`, `area:ground`
   Monopolus verticalis super terram perfectam ≈ 36 Ω; terra Sommerfeld/Norton ut quaestio posterior.

8. **Exitus: relatio textualis NEC-2 more et JSON** — `good first issue`, `area:output`
   Schema JSON stabile in `docs/`; probationes «golden-file».

9. **Aedificatio WebAssembly et spectator canvas pro geometria et exemplaribus 2D** — `help wanted`, `area:wasm`
   Pagina statica sub `docs/demo/`; insere «deck», vide fila et exemplar.

10. **Cum Open Research Institute de Arcano communica: exempla probationis communia et licentiae** — `help wanted`, `docs`
   Disputationem upstream aperi, eventum in `docs/COORDINATION.md` summatim refer (quid commune sit, quid separatum maneat).
