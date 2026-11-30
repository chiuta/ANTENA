# ANTENA — podrijetlo i postupak neovisne implementacije

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · **Hrvatski** · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA je **neovisno implementiran na temelju javnih specifikacija, standarda i udžbenika. Nijedan tuđi izvorni kôd nije kopiran.** Ova datoteka opisuje što je učinjeno; riječ je o inženjerskoj disciplini koja održava podrijetlo provjerljivim, a ne o pravnom savjetu ni o strogom jamstvu „clean-room” postupka (ne postoji zaseban tim za specifikaciju).

## Pravila
1. **Dopušteni ulazi:** javni standardi i specifikacije, udžbenici i recenzirani radovi, javna dokumentacija i *korisniku vidljivo* ponašanje drugih alata.
2. **Zabranjeni ulazi:** dekompilirani ili procurjeli kôd, SDK-ovi ograničeni EULA-om, obrnuti inženjering vlasničkih formata, tablice, nazivi, tekstovi sučelja ili primjeri sadržaja koje su generirali drugi alati.
3. **Podrijetlo po modulu:** navedite javni izvor u doc komentaru modula i dodajte redak u tablicu u nastavku.
4. **Ovisnosti:** samo permisivne licence (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` provodi popis iz `deny.toml`.
5. **Vlastiti nazivi i sheme** za sve za što ne postoji javni standard.
6. **Srodni projekti** navedeni su u `docs/LANDSCAPE.md`; čitanje njihove *dokumentacije* radi određivanja opsega je u redu, kopiranje njihova kôda nije. Provjerite licencu projekta prije nego što uopće pročitate njegov izvorni kôd ako biste ga mogli ponovno implementirati.

## Izjava o pomoći umjetne inteligencije
Početni kostur i njegov početni modul napisani su uz pomoć AI modela (Claude, Anthropic). Autor nema nadzor nad njegovim podacima za učenje; kôd je napisan na temelju javnih izvora navedenih u nastavku. Recenzent kojem je potrebno snažnije jamstvo trebao bi ovo smatrati neovisnom implementacijom s dokumentiranim preostalim rizikom.

## Dnevnik podrijetla
| Modul | Osnova (javna) | Napomene |
|---|---|---|
| GW card, wavelength helpers | NEC-2 dokumentacija (LLNL, javna) i elementarna fizika |  |
