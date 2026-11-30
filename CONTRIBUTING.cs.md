# Přispívání — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · **Čeština** · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Děkujeme za pomoc. ANTENA je nezávisle implementovaný projekt: nekopírujte kód, zdroje ani text z jiných nástrojů; pracujte z veřejných specifikací, učebnic a pozorovaného chování a uveďte, který zdroj jste použili (viz `CLEANROOM.md`).

1. Vyberte si úkol z `docs/issues/` (nebo z jeho issue na GitHubu) a komentářem napište, že si ho berete. Úkoly označené `good first issue` nevyžadují předchozí znalost projektu.
2. Sestavení a testy: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Ke každému přidanému nebo opravenému chování přidejte test. Testy nesmějí potřebovat přístup k síti ani soukromé soubory; ukázková data vytvořte přímo v testu.
4. Parsery a vše, co čte nedůvěryhodný vstup, nesmí nikdy zpanikařit: místo toho vraťte chybu.
5. Za každý nový modul přidejte jeden řádek do tabulky původu v `CLEANROOM.md` (jaký veřejný zdroj sleduje).
6. Změny viditelné pro uživatele zapište do `CHANGELOG.md`. Dokumentace se řídí postupem README v osmi jazycích (angličtina, rumunština, francouzština, italština, španělština, portugalština, němčina, maďarština); oprava překladu je vítaným příspěvkem.
7. Commity: krátký rozkazovací předmět, podepsané (`git commit -s`, Developer Certificate of Origin). Bezpečnostní problémy: viz `SECURITY.md` (soukromě, ne ve veřejném issue).
