# Původ ANTENA a postup nezávislé implementace

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · **Čeština** · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA je **nezávisle implementován z veřejných specifikací, norem a učebnic. Nebyl zkopírován žádný zdrojový kód třetích stran.** Tento soubor popisuje, co bylo uděláno; jde o inženýrskou disciplínu, která udržuje původ kontrolovatelný, nikoli o právní poradenství a ani o přísnou záruku „clean room“ (neexistuje samostatný specifikační tým).

## Pravidla
1. **Povolené vstupy:** veřejné normy a specifikace, učebnice a recenzované články, veřejná dokumentace a *uživatelsky viditelné* chování jiných nástrojů.
2. **Zakázané vstupy:** dekompilovaný nebo uniklý kód, sady SDK omezené licencí EULA, zpětné inženýrství proprietárních formátů, tabulky, názvy, texty rozhraní nebo ukázkový obsah vygenerované jinými nástroji.
3. **Původ po jednotlivých modulech:** uveďte veřejný zdroj v dokumentačním komentáři modulu a přidejte řádek do tabulky níže.
4. **Závislosti:** pouze permisivní licence (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` vynucuje seznam v `deny.toml`.
5. **Vlastní názvy a schémata** pro vše, co nemá veřejnou normu.
6. **Související projekty** jsou uvedeny v `docs/LANDSCAPE.md`; číst jejich *dokumentaci* kvůli rozsahu je v pořádku, kopírovat jejich kód nikoli. Pokud byste projekt mohli implementovat znovu, zkontrolujte jeho licenci ještě před čtením zdrojového kódu.

## Uvedení pomoci AI
Úvodní kostra a její počáteční modul byly napsány s pomocí modelu umělé inteligence (Claude, Anthropic). Autor nemá kontrolu nad jeho trénovacími daty; kód byl napsán podle veřejných zdrojů uvedených níže. Recenzent, který potřebuje silnější záruku, by to měl považovat za nezávislou implementaci s zdokumentovaným zbytkovým rizikem.

## Záznam původu
| Modul | Základ (veřejný) | Poznámky |
|---|---|---|
| Karta GW, pomocné funkce pro vlnovou délku | dokumentace NEC-2 (LLNL, veřejná) a elementární fyzika |  |
