# ANTENA. առաջին տասը խնդիրները

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Ստեղծեք դրանք GitHub-ում `scripts/create-issues.sh OWNER/REPO` հրամանով։ Խնդիրը վերցնելու համար մեկնաբանություն թողեք դրա տակ։

1. **Վերլուծել մնացած քարտերը՝ CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Մեկ ֆունկցիա յուրաքանչյուր քարտի համար՝ նույն ոճով, ինչ `parse_gw`-ն. թեստեր ճիշտ և սխալ կառուցվածքով քարտերի համար. `Deck` տիպ, որը պահում է բոլոր քարտերը հերթականությամբ։

2. **Երկրաչափության ստուգում՝ հատվածի երկարություն, շառավիղ, լարերի հատումներ** — `good first issue`, `area:geometry`
   Զգուշացնել, երբ հատվածը գերազանցում է λ/10-ը կամ շառավիղը > հատված/8 (նշել կանոնի աղբյուրը)։ Վերադարձնել զգուշացումներ, երբեք չանել panic։

3. **Ազատ տարածության դիմադրության մատրիցի լրացում (իմպուլսային բազիս, բարակ լարի կորիզ)** — `help wanted`, `area:solver`
   Փաստաթղթավորել ձևակերպումը՝ հավասարումների հղումներով. ձեռքով միավոր-թեստավորել համաչափությունը և երկհատվածանի դեպքը։

4. **Գծային համակարգի լուծում (սեփական LU՝ մասնակի առանցքավորմամբ, կամ թույլատրող արտոնագրով crate)** — `help wanted`, `area:solver`
   Կոմպլեքս մատրիցներ. պայմանականության թվի պաշտպանություն. թեստ հայտնի 3×3 կոմպլեքս համակարգի դեմ։

5. **Կես-ալիքային դիպոլի մուտքային դիմադրություն՝ ստուգում հրապարակված արժեքների դեմ** — `help wanted`, `tests`, `area:solver`
   Բարակ դիպոլ, 21 հատված. իրական մասը ≈ 73 Ω ± նշված և հիմնավորված հանդուրժողականություն. նշել հղումը։

6. **Ճառագայթման դիագրամ (RP քարտ)՝ հեռավոր դաշտ, ուժեղացում dBi-ով** — `help wanted`, `area:solver`
   Ազիմուտի/բարձրության սկանավորում. համեմատել դիպոլի դիագրամի ձևը վերլուծականի հետ։

7. **Կատարյալ գետին պատկերների եղանակով** — `help wanted`, `area:ground`
   Ուղղահայաց մոնոպոլ կատարյալ գետնի վրա ≈ 36 Ω. Sommerfeld/Norton գետինը՝ հետագա խնդրով։

8. **Ելք՝ NEC-2 ոճի տեքստային զեկույց և JSON** — `good first issue`, `area:output`
   JSON-ի կայուն սխեմա `docs/`-ում. golden-file թեստեր։

9. **WebAssembly կառուցում և canvas դիտիչ երկրաչափության և 2D դիագրամների համար** — `help wanted`, `area:wasm`
   Ստատիկ էջ `docs/demo/`-ում. տեղադրեք deck, տեսեք լարերը և դիագրամը։

10. **Կապ հաստատել Open Research Institute-ի հետ Arcanum-ի շուրջ՝ ընդհանուր թեստային մոդելներ և արտոնագրեր** — `help wanted`, `docs`
   Բացել քննարկում upstream-ում, ամփոփել արդյունքը `docs/COORDINATION.md`-ում (ինչն է ընդհանուր, ինչը՝ առանձին)։
