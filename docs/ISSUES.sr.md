# ANTENA — првих десет задатака

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · **Српски** · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Направите их на GitHub-у помоћу `scripts/create-issues.sh OWNER/REPO`. Оставите коментар на issue-у да бисте га преузели.

1. **Парсирање преосталих картица: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Једна функција по картици, у истом стилу као `parse_gw`; тестови за исправне и неисправне картице; тип `Deck` који држи све картице по редоследу.

2. **Провера геометрије: дужина сегмента, полупречник, пресеци жица** — `good first issue`, `area:geometry`
   Упозорите када сегмент прелази λ/10 или полупречник > сегмент/8 (наведите извор правила). Вратите упозорења, никада не паничите.

3. **Попуњавање матрице импедансе у слободном простору (пулсна база, језгро танке жице)** — `help wanted`, `area:solver`
   Документујте формулацију са референцама на једначине; јединично тестирајте симетрију и случај са два сегмента ручно.

4. **Линеарно решавање (сопствени LU са делимичним пивотирањем или пермисивни crate)** — `help wanted`, `area:solver`
   Комплексне матрице; заштита по броју условљености; тест према познатом комплексном систему 3×3.

5. **Улазна импеданса полуталасног дипола: провера према објављеним вредностима** — `help wanted`, `tests`, `area:solver`
   Танак дипол, 21 сегмент: реални део ≈ 73 Ω ± толеранција која је наведена и образложена; наведите референцу.

6. **Дијаграм зрачења (RP картица): далеко поље, појачање у dBi** — `help wanted`, `area:solver`
   Померање по азимуту/елевацији; упоредите облик дијаграма дипола са аналитичким.

7. **Савршено тло методом лика** — `help wanted`, `area:ground`
   Вертикални монопол изнад савршеног тла ≈ 36 Ω; Sommerfeld/Norton тло као каснији issue.

8. **Излаз: текстуални извештај у NEC-2 стилу и JSON** — `good first issue`, `area:output`
   Стабилна JSON шема у `docs/`; тестови са „златним” датотекама.

9. **WebAssembly изградња и canvas приказивач за геометрију и 2D дијаграме** — `help wanted`, `area:wasm`
   Статичка страница у `docs/demo/`; налепите deck, видите жице и дијаграм.

10. **Контактирајте Open Research Institute у вези са Arcanum: заједнички пробни модели и лиценце** — `help wanted`, `docs`
   Отворите дискусију узводно, резимирајте исход у `docs/COORDINATION.md` (шта се дели, шта остаје одвојено).
