# ANTENA — ilk on vazife

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · **Qırımtatarca** · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Olarnı GitHub'da `scripts/create-issues.sh OWNER/REPO` ile yarat. Üstüne aluv içün issue'ğa yorum yaz.

1. **Qalğan kartalarnı parse et: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Er karta içün bir funktsiya, `parse_gw` bilen aynı üslüpte; doğru ve bozuq kartalar içün sınavlar; barlıq kartalarnı sıra ile saqlağan `Deck` tipi.

2. **Geometriya tekşerüvi: segment uzunlığı, radius, tel kesişmeleri** — `good first issue`, `area:geometry`
   Segment λ/10'dan uzun yaki radius > segment/8 olğanda ihtar ber (qaide çeşmesini köster). İhtarlarnı qaytar, asla panic yapma.

3. **Boş fezada impedans matritsasını toldurmaq (pulse basis, thin-wire kernel)** — `help wanted`, `area:solver`
   Formulirovkanı denklem añlatmaları ile hüjjetle; simmetriyanı ve eki segmentli alnı elden sınav et.

4. **Çizgili çözüv (öz LU, qısmen pivotlaşma ile yaki müsaadeli crate)** — `help wanted`, `area:solver`
   Kompleks matritsalar; şart sanı qorucısı; belli 3×3 kompleks sistema bilen sına.

5. **Yarım dalğalı dipolniñ kirüv impedansı: neşir etilgen deñerlerge qarşı tasdıqla** — `help wanted`, `tests`, `area:solver`
   İncecik dipol, 21 segment: aqiqiy qısım ≈ 73 Ω ± köstergen ve esaslandırılğan tolerans; añlatmanı köster.

6. **Şuâlanuv nümunesi (RP kartası): uzaq saha, dBi ile qazanç** — `help wanted`, `area:solver`
   Azimut/yüksek aralığı taramı; dipol nümunesiniñ şeklini analitik olğanı ile ölçeştir.

7. **Aks usulı ile mükemmel zemin** — `help wanted`, `area:ground`
   Mükemmel zemin üzerindeki tik monopol ≈ 36 Ω; Sommerfeld/Norton zemini soñki issue olaraq.

8. **Çıqış: NEC-2 üslübinde metin raporı ve JSON** — `good first issue`, `area:output`
   `docs/` içinde sabit JSON şeması; golden-file sınavları.

9. **WebAssembly yığımı ve geometriya ile 2D nümuneler içün canvas körsetici** — `help wanted`, `area:wasm`
   `docs/demo/` astında statik saife; deck'ni yapıştır, telleri ve nümuneni kör.

10. **Arcanum aqqında Open Research Institute bilen bağlan: ortaq sınav modelleri ve lisenziyalar** — `help wanted`, `docs`
   Yuqarıda munaqaşa aç, neticeni `docs/COORDINATION.md` içinde hulâsala (nelerniñ ortaq olğanı, nelerniñ ayrı qalğanı).
