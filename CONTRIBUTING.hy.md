# Ներդրում ունենալու ուղեցույց. ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · **Հայերեն** · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Շնորհակալություն օգնելու համար։ ANTENA-ը անկախ կերպով իրականացվող նախագիծ է. մի պատճենեք կոդ, ռեսուրսներ կամ տեքստ այլ գործիքներից, աշխատեք հանրային ճշգրտագրերի, դասագրքերի և դիտարկված վարքագծի հիման վրա և նշեք, թե որ աղբյուրն եք օգտագործել (տես `CLEANROOM.md`)։

1. Ընտրեք խնդիր `docs/issues/`-ից (կամ դրա GitHub issue-ից) և մեկնաբանությամբ նշեք, որ վերցնում եք այն։ `good first issue` պիտակով խնդիրները նախագծի մասին նախնական գիտելիք չեն պահանջում։
2. Կառուցում և փորձարկում՝ `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`։
3. Ավելացրեք թեստ ձեր ավելացրած կամ ուղղած յուրաքանչյուր վարքագծի համար։ Թեստերը չպետք է պահանջեն ցանցային հասանելիություն կամ մասնավոր ֆայլեր. նմուշային տվյալները կառուցեք հենց թեստի մեջ։
4. Վերլուծիչները և վստահություն չվայելող մուտքագրում կարդացող ցանկացած բան երբեք չպետք է panic անի. փոխարենը վերադարձրեք սխալ։
5. Յուրաքանչյուր նոր մոդուլի համար `CLEANROOM.md`-ի ծագման աղյուսակում ավելացրեք մեկ տող (թե որ հանրային աղբյուրին է այն հետևում)։
6. Օգտատիրոջը տեսանելի փոփոխությունները նշեք `CHANGELOG.md`-ում։ Փաստաթղթերը հետևում են README-ի ութ լեզվով խողովակաշարին (անգլերեն, ռումիներեն, ֆրանսերեն, իտալերեն, իսպաներեն, պորտուգալերեն, գերմաներեն, հունգարերեն). թարգմանության ուղղումը ողջունելի ներդրում է։
7. Commit-ներ՝ կարճ հրամայական վերնագիր, ստորագրված (`git commit -s`, Developer Certificate of Origin)։ Անվտանգության հարցեր՝ տես `SECURITY.md` (մասնավոր կարգով, ոչ թե հրապարակային issue-ով)։
