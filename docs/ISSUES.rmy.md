# ANTENA — e angluna deš buti

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · **Romani čhib** · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Kera len ko GitHub le `scripts/create-issues.sh OWNER/REPO`. Pišin jekh komentar ko issue te phenes kaj lea les.

1. **Parsin e avre cardurja: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Jekh funkcija pe card, o ista stilo sar `parse_gw`; testurja vaś e lačhe thaj phagarde cardurja; jekh `Deck` tipo so ikerel sa e cardurja ando order.

2. **Geometry validacija: segment baripe, radius, wire intersections** — `good first issue`, `area:geometry`
   Dikhav jekh avertismento kana jekh segment si majbaro sar λ/10 vaj radius > segment/8 (phen o izvor le pravilosko). Irin avertismentura, ni kana panic.

3. **Free-space impedance matrix fill (pulse basis, thin-wire kernel)** — `help wanted`, `area:solver`
   Dokumentin e formulacija le ekvacija referencenca; unit-testin simetrija thaj jekh duj-segment kazo ko vast.

4. **Linear solve (korkoro LU le partial pivoting vaj jekh permisive crate)** — `help wanted`, `area:solver`
   Komplekse matricurja; condition-number guard; test pe jekh džandino 3×3 komplekso sistemo.

5. **Half-wave dipole input impedance: validin pe publikuime vrednostura** — `help wanted`, `tests`, `area:solver`
   Thin dipole, 21 segmenturja: reali kotor ≈ 73 Ω ± tolerancija phendi thaj justifikuime; phen i referenca.

6. **Radiation pattern (RP card): far field, gain ando dBi** — `help wanted`, `area:solver`
   Azimuth/elevation sweep; komparin e dipole pattern forma le analitikaja.

7. **Perfect ground le image method** — `help wanted`, `area:ground`
   Vertikalo monopole pe perfect ground ≈ 36 Ω; Sommerfeld/Norton ground sar jekh majpalutno issue.

8. **Output: NEC-2-stilo text report thaj JSON** — `good first issue`, `area:output`
   Stabilno JSON schema ando `docs/`; golden-file testurja.

9. **WebAssembly build thaj jekh canvas viewer vaś geometria thaj 2D patternurja** — `help wanted`, `area:wasm`
   Static pagina tela `docs/demo/`; thov jekh deck, dikh e wirurja thaj o pattern.

10. **Vakerav le Open Research Institute vaś o Arcanum: ažutine test modelurja thaj licenci** — `help wanted`, `docs`
   Ušťar jekh diskusija upstream, rezumin o rezultato ando `docs/COORDINATION.md` (so si ažutino, so ačhel alăg).
