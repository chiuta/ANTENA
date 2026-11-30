# ANTENA — ilk on görev

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Bunları GitHub'da `scripts/create-issues.sh OWNER/REPO` ile oluşturun. Üstlenmek için bir konuya yorum yazın.

1. **Kalan kartları ayrıştırın: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Her kart için bir fonksiyon, `parse_gw` ile aynı tarzda; geçerli ve bozuk kartlar için testler; tüm kartları sırayla tutan bir `Deck` türü.

2. **Geometri doğrulaması: segment uzunluğu, yarıçap, tel kesişimleri** — `good first issue`, `area:geometry`
   Bir segment λ/10'u aştığında veya yarıçap > segment/8 olduğunda uyarın (kural kaynağını belirtin). Uyarıları döndürün, asla panik yapmayın.

3. **Serbest uzay empedans matrisinin doldurulması (darbe tabanı, ince tel çekirdeği)** — `help wanted`, `area:solver`
   Formülasyonu denklem referanslarıyla belgeleyin; simetriyi ve elle hesaplanmış iki segmentli bir durumu birim testle sınayın.

4. **Doğrusal çözüm (kısmi pivotlamalı kendi LU'muz veya izin verici bir crate)** — `help wanted`, `area:solver`
   Karmaşık matrisler; koşul sayısı koruması; bilinen bir 3×3 karmaşık sisteme karşı test.

5. **Yarım dalga dipolün giriş empedansı: yayımlanmış değerlere karşı doğrulama** — `help wanted`, `tests`, `area:solver`
   İnce dipol, 21 segment: gerçek kısım ≈ 73 Ω ± belirtilen ve gerekçelendirilen tolerans; kaynağı belirtin.

6. **Işıma örüntüsü (RP kartı): uzak alan, dBi cinsinden kazanç** — `help wanted`, `area:solver`
   Azimut/yükseklik taraması; dipol örüntüsünün biçimini analitik olanla karşılaştırın.

7. **Görüntü yöntemiyle mükemmel zemin** — `help wanted`, `area:ground`
   Mükemmel zemin üzerindeki dikey monopol ≈ 36 Ω; Sommerfeld/Norton zemini daha sonraki bir konu olarak.

8. **Çıktı: NEC-2 tarzı metin raporu ve JSON** — `good first issue`, `area:output`
   `docs/` içinde kararlı JSON şeması; golden-file testleri.

9. **WebAssembly derlemesi ve geometri ile 2B örüntüler için bir canvas görüntüleyici** — `help wanted`, `area:wasm`
   `docs/demo/` altında statik sayfa; bir deste yapıştırın, telleri ve örüntüyü görün.

10. **Arcanum hakkında Open Research Institute ile iletişime geçin: ortak test modelleri ve lisanslar** — `help wanted`, `docs`
   Üst projede bir tartışma açın, sonucu `docs/COORDINATION.md` içinde özetleyin (nelerin paylaşıldığı, nelerin ayrı kaldığı).
