# ANTENA — prejardhja dhe procedura e zbatimit të pavarur

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · **Shqip** · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA është **zbatuar në mënyrë të pavarur nga specifikime publike, standarde dhe tekste mësimore. Nuk është kopjuar asnjë kod burimor i palëve të treta.** Ky skedar tregon çfarë u bë; është një disiplinë inxhinierike që e mban prejardhjen të auditueshme, jo këshillë juridike dhe jo garanci strikte clean-room (nuk ekziston ekip i veçantë specifikimesh).

## Rregullat
1. **Burime të lejuara:** standarde dhe specifikime publike, tekste mësimore dhe artikuj të recensuar nga kolegët, dokumentacion publik dhe sjellja *e dukshme për përdoruesin* e mjeteve të tjera.
2. **Burime të ndaluara:** kod i dekompiluar ose i rrjedhur, SDK me kufizime EULA, inxhinieri e kundërt e formateve pronësore, tabelat e gjeneruara, emrat, tekstet e ndërfaqes ose përmbajtja shembull e mjeteve të tjera.
3. **Prejardhja sipas modulit:** emërtoni burimin publik në komentin dokumentues të modulit dhe shtoni një rresht në tabelën më poshtë.
4. **Varësitë:** vetëm licenca lejuese (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` zbaton listën në `deny.toml`.
5. **Emra dhe skema të veta** për çdo gjë pa standard publik.
6. **Projektet e ngjashme** renditen në `docs/LANDSCAPE.md`; leximi i *dokumentacionit* të tyre për të kuptuar fushëveprimin lejohet, kopjimi i kodit të tyre jo. Kontrolloni licencën e një projekti përpara se të lexoni edhe kodin e tij burimor, nëse mund ta rizbatoni.

## Njoftim për ndihmën e AI-së
Skeleti fillestar dhe moduli i tij fillestar u shkruan me një model AI (Claude, Anthropic). Të dhënat e stërvitjes së tij nuk janë nën kontrollin e autorit; kodi u shkrua nga burimet publike të emërtuara më poshtë. Një recensent që kërkon siguri më të fortë duhet ta trajtojë këtë si një zbatim të pavarur me një rrezik të mbetur të dokumentuar.

## Regjistri i prejardhjes
| Moduli | Baza (publike) | Shënime |
|---|---|---|
| Karta GW, ndihmësit e gjatësisë së valës | dokumentacioni NEC-2 (LLNL, publik) dhe fizika elementare |  |
