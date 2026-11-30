# Katkıda bulunma — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · **Türkçe** · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Yardımınız için teşekkürler. ANTENA bağımsız olarak geliştirilen bir projedir: diğer araçlardan kod, varlık veya metin kopyalamayın; kamuya açık şartnamelerden, ders kitaplarından ve gözlemlenen davranıştan yararlanın ve hangi kaynağı kullandığınızı belirtin (bkz. `CLEANROOM.md`).

1. `docs/issues/` içinden (veya GitHub'daki karşılığından) bir görev seçin ve bir yorumla onu üstlendiğinizi belirtin. `good first issue` etiketli görevler, proje hakkında önceden bilgi gerektirmez.
2. Derleyin ve test edin: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Eklediğiniz veya düzelttiğiniz her davranış için bir test ekleyin. Testler ağ erişimine veya özel dosyalara ihtiyaç duymamalıdır; örnek verileri testin içinde oluşturun.
4. Ayrıştırıcılar ve güvenilmeyen girdiyi okuyan her şey asla panik yapmamalıdır: bunun yerine hata döndürün.
5. Her yeni modül için `CLEANROOM.md` içindeki köken tablosuna bir satır ekleyin (hangi kamuya açık kaynağı izlediği).
6. Kullanıcıya görünen değişiklikleri `CHANGELOG.md` içine not edin. Belgeler, sekiz dilde (İngilizce, Rumence, Fransızca, İtalyanca, İspanyolca, Portekizce, Almanca, Macarca) README hattını izler; çeviri düzeltmesi hoş karşılanan bir katkıdır.
7. Commit'ler: kısa, emir kipinde bir konu satırı, imzalı (`git commit -s`, Developer Certificate of Origin). Güvenlik sorunları: bkz. `SECURITY.md` (herkese açık bir konu olarak değil, özel olarak).
