# ANTENA — NEC-2-ի հետ համատեղելի լարային ալեհավաքների լուծիչ (մոմենտների մեթոդ)՝ դիտարկիչի ինտերֆեյսով։

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Տարբերակ: 0.1.0-alpha.1 · Վերջին թարմացումը: 2026-11-22

🌐 https://antena.chiuta.ro

## Կարգավիճակ

Վաղ կմախք (նախաալֆա)․ աշխատանքային տարածքը (workspace) կառուցվում է, և թեստերը CI-ում անցնում են։ Յուրաքանչյուր պլանավորված հնարավորություն բաց խնդիր է `docs/issues/`-ում։

## Պլանավորված շրջանակ

- NEC-2-ի մնացած քարտերի (CM, CE, GE, EX, FR, RP, EN) վերլուծություն և երկրաչափության ստուգում։
- Մոմենտների մեթոդ բարակ լարերի համար․ իմպեդանսի մատրիցի լրացում և գծային լուծիչ։
- Կես ալիքի դիպոլի մուտքային իմպեդանսը՝ ստուգված հրապարակված արժեքներով։
- Ճառագայթման դիագրամ (RP քարտ), ուժեղացում dBi-ով և կատարյալ գետին՝ պատկերների մեթոդով։
- NEC-2 ոճի տեքստային զեկույց՝ JSON-ի հետ, և WebAssembly կառուցում՝ կտավով դիտիչով երկրաչափության և 2D դիագրամների համար։

Սրանցից ոչինչ դեռ իրականացված չէ․ յուրաքանչյուր կետ բաց խնդիր է `docs/issues/`-ում։

## Կառուցում և թեստավորում

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Ներդրում

Կարդացեք `CONTRIBUTING.md`-ը, `docs/issues/`-ից ընտրեք `good first issue` պիտակով խնդիր և բացեք pull request։ Ոչ մի ներդրում շատ փոքր չէ․ հաշվում է աղյուսակի տողը, թեստը կամ թարգմանությունը։

## Անկախ իրականացում

Գրված է հանրային ճշգրտումների և դասագրքերի հիման վրա․ երրորդ կողմի ոչ մի սկզբնական կոդ չի պատճենվել (տե՛ս `CLEANROOM.md`)։

## Արտոնագիր

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Աջակցություն

Առանց առևտրի (trade-free)․ առանց հետևման, առանց գովազդի։ Եթե օգտակար է, կարող եք աջակցել հեղինակին․ https://buymeacoffee.com/echo.of.the.strings
