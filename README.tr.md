# ANTENA — NEC-2 uyumlu tel anten çözücü (moment yöntemi), tarayıcı arayüzlü.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0-alpha.1 · Son güncelleme: 2026-11-22

🌐 https://antena.chiuta.ro

## Durum

Erken iskelet (alfa öncesi): çalışma alanı (workspace) derleniyor ve testler CI'da geçiyor. Planlanan her özellik `docs/issues/` içinde açık bir görevdir.

## Planlanan kapsam

- Kalan NEC-2 kartlarının (CM, CE, GE, EX, FR, RP, EN) ayrıştırılması ve geometri doğrulaması.
- İnce teller için moment yöntemi: empedans matrisinin doldurulması ve doğrusal bir çözücü.
- Yarım dalga dipolün giriş empedansının yayımlanmış değerlerle doğrulanması.
- Işıma örüntüsü (RP kartı), dBi cinsinden kazanç ve görüntü yöntemiyle mükemmel zemin.
- NEC-2 tarzı metin raporu ile JSON ve geometri ile 2B örüntüler için tuval görüntüleyicili bir WebAssembly derlemesi.

Bunların hiçbiri henüz uygulanmadı: her madde `docs/issues/` içinde açık bir görevdir.

## Derleme ve test

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Katkıda bulunun

`CONTRIBUTING.md` dosyasını okuyun, `docs/issues/` içinden `good first issue` etiketli bir görev seçin ve bir pull request açın. Hiçbir katkı küçük değildir: bir tablo satırı, bir test ya da bir çeviri de sayılır.

## Bağımsız uygulama

Kamuya açık belirtimlerden ve ders kitaplarından yazılmıştır; üçüncü tarafların hiçbir kaynak kodu kopyalanmamıştır (bkz. `CLEANROOM.md`).

## Lisans

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Ticaretsiz (trade-free): izleme yok, reklam yok. Faydalı bulduysanız yazara destek olabilirsiniz: https://buymeacoffee.com/echo.of.the.strings
