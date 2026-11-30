# Pôvod ANTENA a postup nezávislej implementácie

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · **Slovenčina** · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA je **nezávisle implementovaný na základe verejných špecifikácií, noriem a učebníc. Nebol skopírovaný žiadny zdrojový kód tretích strán.** Tento súbor popisuje, čo sa urobilo; ide o inžiniersku disciplínu, ktorá umožňuje overiť pôvod kódu, nie o právne poradenstvo ani o prísnu záruku metódy clean-room (neexistuje samostatný tím pre špecifikácie).

## Pravidlá
1. **Povolené vstupy:** verejné normy a špecifikácie, učebnice a recenzované odborné práce, verejná dokumentácia a *používateľsky viditeľné* správanie iných nástrojov.
2. **Zakázané vstupy:** dekompilovaný alebo uniknutý kód, SDK obmedzené licenciou EULA, reverzné inžinierstvo proprietárnych formátov, tabuľky, názvy, texty rozhrania alebo ukážkový obsah vygenerované inými nástrojmi.
3. **Pôvod po moduloch:** uveďte verejný zdroj v dokumentačnom komentári modulu a pridajte riadok do tabuľky nižšie.
4. **Závislosti:** iba permisívne licencie (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` vynucuje zoznam v `deny.toml`.
5. **Vlastné názvy a schémy** pre všetko, čo nemá verejný štandard.
6. **Súvisiace projekty** sú uvedené v `docs/LANDSCAPE.md`; čítať ich *dokumentáciu* kvôli rozsahu je v poriadku, kopírovať ich kód nie. Ak by ste projekt mohli reimplementovať, skontrolujte jeho licenciu ešte predtým, než si prečítate jeho zdrojový kód.

## Vyhlásenie o použití umelej inteligencie
Úvodná kostra a jej východiskový modul boli napísané s pomocou modelu umelej inteligencie (Claude, Anthropic). Jeho trénovacie dáta nie sú pod kontrolou autora; kód bol napísaný z verejných zdrojov uvedených nižšie. Recenzent, ktorý potrebuje silnejšie záruky, by to mal považovať za nezávislú implementáciu s zdokumentovaným zvyškovým rizikom.

## Záznam o pôvode
| Modul | Základ (verejný) | Poznámky |
|---|---|---|
| GW card, wavelength helpers | dokumentácia NEC-2 (LLNL, verejná) a elementárna fyzika |  |
