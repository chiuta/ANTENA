# Proveno de ANTENA kaj proceduro de sendependa realigo

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · **Esperanto** · [Latina](CLEANROOM.la.md)

ANTENA estas **sendepende realigita laŭ publikaj specifoj, normoj kaj lernolibroj. Neniu fremda fontkodo estis kopiita.** Ĉi tiu dosiero diras, kio estis farita; ĝi estas inĝenieria disciplino, kiu konservas la provenon kontrolebla, ne jura konsilo, kaj ne strikta garantio de “clean-room” (ne ekzistas aparta teamo de specifado).

## Reguloj
1. **Permesataj enigoj:** publikaj normoj kaj specifoj, lernolibroj kaj recenzitaj sciencaj artikoloj, publika dokumentaro kaj *uzanto-videbla* konduto de aliaj iloj.
2. **Malpermesataj enigoj:** dekompilita aŭ likita kodo, SDK-oj limigitaj de EULA, inversa inĝenierado de proprietaj formatoj, tabeloj generitaj de aliaj iloj, nomoj, UI-ĉenoj aŭ specimena enhavo.
3. **Proveno laŭ modulo:** nomu la publikan fonton en la dokumenta komento de la modulo kaj aldonu linion al la suba tabelo.
4. **Dependecoj:** nur permesemaj licencoj (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` devigas la liston en `deny.toml`.
5. **Propraj nomoj kaj skemoj** por ĉio, kio ne havas publikan normon.
6. **Rilataj projektoj** estas listigitaj en `docs/LANDSCAPE.md`; legi ilian *dokumentaron* por ekscii la amplekson estas permesite, kopii ilian kodon ne. Kontrolu la licencon de projekto antaŭ ol legi eĉ ĝian fontkodon, se vi eble reimplementos ĝin.

## Malkaŝo pri AI-helpo
La komenca skeleto kaj ĝia komenca modulo estis verkitaj kun AI-modelo (Claude, Anthropic). Ĝiaj trejnaj datumoj ne estas sub la kontrolo de la aŭtoro; la kodo estis verkita laŭ la publikaj fontoj nomitaj sube. Kontrolanto, kiu bezonas pli fortan certigon, traktu ĉi tion kiel sendependan realigon kun dokumentita resta risko.

## Provena registro
| Modulo | Bazo (publika) | Notoj |
|---|---|---|
| GW card, wavelength helpers | NEC-2-dokumentaro (LLNL, publika) kaj elementa fiziko |  |
