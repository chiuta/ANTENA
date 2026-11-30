# ANTENA proveniensa thaj procedura vaś e korkoro implementacija

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · **Romani čhib** · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA si **implementuime korkoro katar e publike specifikaciji, standarde thaj lila vaś e sikljovipe. Khanči kod katar aver nai kopiisardo.** Kava file phenel so kerdilo; si jekh inžinerikani disciplina so mukhel e proveniensa te šaj te kontrolisarel pes, na si juridikano godaver, thaj na si strikto garancija clean-room (nane alăg ekipa vaś e specifikaciji).

## Pravilurja
1. **Inputura so si alaude:** publike standarde thaj specifikaciji, lila vaś e sikljovipe thaj peer-reviewed lila, publiko dokumentacija thaj o *dikhlo le istemalnikoso* kerdipe le averen instrumentenqo.
2. **Inputura so si zabranime:** dekompilime vaj čorde kod, SDK-urja le EULA-qe zabranimasa, proprietar format reverse engineering, tabele, nava, UI stringurja vaj semplo sadržaj kerde le averen instrumentenqe.
3. **Proveniensa pe modulo:** thov o publiko izvor ando doc comment le moduloso thaj thov jekh rig ando tabelo tele.
4. **Dependensiji:** samo permisive licenci (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` sikavel e lista ando `deny.toml`.
5. **Korkoro nava thaj sheme** vaś sa so nane le publiko standardo.
6. **Kolegirime proekturja** si ande lista ando `docs/LANDSCAPE.md`; te citines lengi *dokumentacija* vaś o scope si šukar, te kopiisares lengo kod na. Dikh e licenca le proektosqi angleder te citines o izvor, te šaj te implementisares les palpale.

## AI assistance disclosure
O ankalutno skeleto thaj lesko startuime modulo sas ginde jekh AI modelosa (Claude, Anthropic). Lesko trening data nai ko autoris; o kod sas ginde katar e publike izvorja so si anavde tele. Jekh reviewer so mangel buteder garancija trebuj te dikhel kava sar korkoro implementacija le dokumentuime ačhardo riskosa.

## Provenance log
| Modulo | Baza (publiko) | Notiči |
|---|---|---|
| GW card, wavelength helpers | NEC-2 dokumentacija (LLNL, publiko) thaj elementari fizika |  |
