# ANTENA köken ve bağımsız uygulama prosedürü

[English](CLEANROOM.md) · [Română](CLEANROOM.ro.md) · [Français](CLEANROOM.fr.md) · [Italiano](CLEANROOM.it.md) · [Español](CLEANROOM.es.md) · [Português](CLEANROOM.pt.md) · [Deutsch](CLEANROOM.de.md) · [Magyar](CLEANROOM.hu.md) · [Українська](CLEANROOM.uk.md) · [Romani čhib](CLEANROOM.rmy.md) · **Türkçe** · [Qırımtatarca](CLEANROOM.crh.md) · [Русский](CLEANROOM.ru.md) · [Српски](CLEANROOM.sr.md) · [Slovenčina](CLEANROOM.sk.md) · [Български](CLEANROOM.bg.md) · [Hrvatski](CLEANROOM.hr.md) · [Ελληνικά](CLEANROOM.el.md) · [ייִדיש](CLEANROOM.yi.md) · [Čeština](CLEANROOM.cs.md) · [Polski](CLEANROOM.pl.md) · [Հայերեն](CLEANROOM.hy.md) · [Русиньскый язык](CLEANROOM.rue.md) · [Shqip](CLEANROOM.sq.md) · [Македонски](CLEANROOM.mk.md) · [Esperanto](CLEANROOM.eo.md) · [Latina](CLEANROOM.la.md)

ANTENA, **kamuya açık şartnamelerden, standartlardan ve ders kitaplarından bağımsız olarak geliştirilmiştir. Hiçbir üçüncü taraf kaynak kodu kopyalanmamıştır.** Bu dosya, yapılanları anlatır; kökenin denetlenebilir kalmasını sağlayan bir mühendislik disiplinidir, hukuki tavsiye değildir ve katı bir clean-room (temiz oda) güvencesi de değildir (ayrı bir şartname ekibi yoktur).

## Kurallar
1. **İzin verilen girdiler:** kamuya açık standartlar ve şartnameler, ders kitapları ve hakemli makaleler, kamuya açık belgeler ve diğer araçların *kullanıcı tarafından görülebilen* davranışı.
2. **Yasak girdiler:** derlemesi geri çevrilmiş (decompile) veya sızdırılmış kod, EULA kısıtlamalı SDK'lar, tescilli biçimlerin tersine mühendisliği, diğer araçların ürettiği tablolar, adlar, arayüz metinleri veya örnek içerik.
3. **Modül başına köken:** kamuya açık kaynağı modülün belge yorumunda belirtin ve aşağıdaki tabloya bir satır ekleyin.
4. **Bağımlılıklar:** yalnızca izin verici (permissive) lisanslar (MIT, Apache-2.0, BSD, ISC, Zlib, CC0); `cargo deny check`, `deny.toml` içindeki listeyi denetler.
5. **Kamuya açık standardı olmayan her şey için kendi adlarımız ve şemalarımız.**
6. **İlgili projeler** `docs/LANDSCAPE.md` içinde listelenmiştir; kapsamı anlamak için onların *belgelerini* okumak serbesttir, kodlarını kopyalamak değildir. Bir projeyi yeniden uygulama ihtimaliniz varsa, kaynak kodunu okumadan önce bile lisansını kontrol edin.

## Yapay zekâ desteği bildirimi
İlk iskelet ve başlangıç modülü bir yapay zekâ modeli (Claude, Anthropic) ile yazılmıştır. Eğitim verileri yazarın denetiminde değildir; kod, aşağıda adı geçen kamuya açık kaynaklardan yazılmıştır. Daha güçlü bir güvenceye ihtiyaç duyan bir gözden geçirici, bunu belgelenmiş artık riski olan bağımsız bir uygulama olarak değerlendirmelidir.

## Köken günlüğü
| Modül | Dayanak (kamuya açık) | Notlar |
|---|---|---|
| GW card, wavelength helpers | NEC-2 belgeleri (LLNL, kamuya açık) ve temel fizik |  |
