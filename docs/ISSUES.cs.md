# ANTENA — prvních deset úkolů

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · **Čeština** · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvořte je na GitHubu pomocí `scripts/create-issues.sh OWNER/REPO`. Úkol si přivlastníte komentářem u příslušného issue.

1. **Parsování zbývajících karet: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Jedna funkce na kartu, ve stejném stylu jako `parse_gw`; testy pro správné i poškozené karty; typ `Deck`, který drží všechny karty v pořadí.

2. **Validace geometrie: délka segmentu, poloměr, křížení drátů** — `good first issue`, `area:geometry`
   Upozornit, když segment přesahuje λ/10 nebo poloměr > segment/8 (uveďte zdroj pravidla). Vracet varování, nikdy nepanikařit.

3. **Naplnění matice impedancí ve volném prostoru (pulzní báze, jádro tenkého drátu)** — `help wanted`, `area:solver`
   Zdokumentujte formulaci s odkazy na rovnice; jednotkově otestujte symetrii a případ dvou segmentů spočítaný ručně.

4. **Řešení lineární soustavy (vlastní LU s částečným pivotováním nebo permisivní crate)** — `help wanted`, `area:solver`
   Komplexní matice; ochrana podle čísla podmíněnosti; test na známé komplexní soustavě 3×3.

5. **Vstupní impedance půlvlnného dipólu: ověření podle publikovaných hodnot** — `help wanted`, `tests`, `area:solver`
   Tenký dipól, 21 segmentů: reálná část ≈ 73 Ω ± uvedená a zdůvodněná tolerance; uveďte odkaz na zdroj.

6. **Vyzařovací diagram (karta RP): vzdálené pole, zisk v dBi** — `help wanted`, `area:solver`
   Přehled v azimutu a elevaci; porovnejte tvar diagramu dipólu s analytickým.

7. **Dokonalá zem metodou zrcadlení** — `help wanted`, `area:ground`
   Vertikální monopól nad dokonalou zemí ≈ 36 Ω; zem podle Sommerfelda/Nortona jako pozdější issue.

8. **Výstup: textová zpráva ve stylu NEC-2 a JSON** — `good first issue`, `area:output`
   Stabilní schéma JSON v `docs/`; testy se vzorovými soubory (golden-file).

9. **Sestavení pro WebAssembly a prohlížeč na plátně pro geometrii a 2D diagramy** — `help wanted`, `area:wasm`
   Statická stránka v `docs/demo/`; vložte deck, uvidíte dráty i diagram.

10. **Kontaktovat Open Research Institute ohledně Arcanum: sdílené testovací modely a licence** — `help wanted`, `docs`
   Otevřete diskusi v upstreamu a shrňte výsledek v `docs/COORDINATION.md` (co se sdílí, co zůstává oddělené).
