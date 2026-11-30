# ANTENA — першых десец задачох

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · **Русиньскый язык** · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створце їх на GitHub зоз `scripts/create-issues.sh OWNER/REPO`. Жебы сте задачу взали на себе, напишце коментар при нєй.

1. **Парсовац остатнї карти: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Єдна функция на карту, у тим самим стилу як `parse_gw`; тести за красни и похибни карти; тип `Deck`, хтори содржи вшитки карти по реду.

2. **Валидация ґеометриї: длужина сеґменту, радіус, пресеки дротох** — `good first issue`, `area:geometry`
   Упозор кед сеґмент преходзи λ/10 або радіус > сеґмент/8 (наведзце жридло правила). Врац упозореня, нїґда не падай.

3. **Наполнєнє матрици импедансу у вольним просторе (пульсна база, тонки дротови кернел)** — `help wanted`, `area:solver`
   Документуй формулацию зоз одкажованьми на ровніци; одтестуй симетрию и случай двох сеґментох рушнє.

4. **Лінеарне ришенє (власни LU з часткову пивотизацию або пермісивна crate)** — `help wanted`, `area:solver`
   Комплексни матрици; ґард числа условенросци; тест напроцив знатому комплексному систему 3×3.

5. **Вступна импеданса полуталасного диполу: валидация напроцив обявеных вредносцох** — `help wanted`, `tests`, `area:solver`
   Тонки диполь, 21 сеґмент: реална часц ≈ 73 Ω ± толеранция, хтора є наведзена и обгрунтована; наведзце референцию.

6. **Дияґрам вижарьованя (карта RP): далєке поле, здобуток у dBi** — `help wanted`, `area:solver`
   Преглядованє по азімуту/елеваций; порівнай облик диаґраму диполу зоз аналитичним.

7. **Совершена жем по методи образу** — `help wanted`, `area:ground`
   Вертикални монополь над совершену жем ≈ 36 Ω; Sommerfeld/Norton жем як познєйша задача.

8. **Выход: звит у стилу NEC-2 и JSON** — `good first issue`, `area:output`
   Стабилна JSON-схема у `docs/`; тести зоз „golden“ датотеками.

9. **WebAssembly збудова и canvas-прегляднїк за ґеометрию и 2D диаґрами** — `help wanted`, `area:wasm`
   Статична старонка под `docs/demo/`; вложце deck и видзце дроты и диаґрам.

10. **Контактуй Open Research Institute о Arcanum: заєднїцки тест-моделє и ліцензиї** — `help wanted`, `docs`
   Отвор дискусию у верхним проєкту, резултат склади до `docs/COORDINATION.md` (цо ше дзелї, цо остава окреме).
