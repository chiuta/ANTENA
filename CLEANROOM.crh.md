# ANTENA menşe ve müstaqil icra usulı

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · [Türkçe](CLEANROOM.tr.md) · **Qırımtatarca** · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA **açıq şartnamelerden, standartlardan ve derslıklerden müstaqil surette icra etilgen. Üçünci taraf çeşme kodu köçürilmegen.** Bu dosye nelerniñ yapılğanını añlata; bu menşeniñ tekşerilip bilinüvini saqlağan mühendislik intizamıdır, hukuqiy tavsiye degil ve qatı clean-room kafaleti degil (ayrı şartname taqımı yoq).

## Qaideler
1. **Ruhsat berilgen kirdiler:** açıq standartlar ve şartnameler, derslikler ve hakemli ilmiy makaleler, açıq hüjjetler ve ğayrı vasıtalarnıñ *qullanıcığa körünğen* davranışı.
2. **Yasaq etilgen kirdiler:** dekompilyasiya etilgen yaki sızdırılğan kod, EULA ile çeklengen SDK'lar, tescilli format tersine mühendisligi, ğayrı vasıtalar tarafından yaratılğan cedveller, adlar, interfeys satırları yaki nümune mündericesi.
3. **Er modul içün menşe:** açıq çeşmeni modulniñ doc yorumında köster ve aşağıdaki cedvelge bir satır qoş.
4. **Bağlılıqlar:** yalıñız müsaadeli lisenziyalar (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check` `deny.toml` içindeki cedvelni zorlay.
5. **Öz adlar ve şemalar** — açıq standartı olmağan er şey içün.
6. **Alâqadar proyektler** `docs/LANDSCAPE.md` içinde sanalğan; olarnıñ *hüjjetlerini* kenişlik içün oqumaq mümkün, kodlarını köçürmek mümkün degil. Eger bir proyektni tekrar icra etmege mümkün ise, çeşme kodunı oqumazdan evel onıñ lisenziyasını tekşer.

## Suni aqıl yardımı beyanı
İptidaiy iskelet ve onıñ başlanğıç moduli bir suni aqıl modeli (Claude, Anthropic) ile yazılğan. Onıñ oqutuv malümatı müellifniñ nezaretinde degil; kod aşağıda adı keçken açıq çeşmelerden yazılğan. Daha küçlü emin olmağa muhtac bir tekşerici bunı hüjjetlenğen qalğan hatarlı müstaqil icra olaraq qabul etmeli.

## Menşe jurnalı
| Modul | Esas (açıq) | Qayd |
|---|---|---|
| GW card, wavelength helpers | NEC-2 hüjjetleri (LLNL, açıq) ve ibtidaiy fizika |  |
