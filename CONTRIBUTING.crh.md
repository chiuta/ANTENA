# Hisse qoşuv — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · **Qırımtatarca** · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Yardım etkeniñiz içün rahmet. ANTENA müstaqil icra etilgen proyekttir: ğayrı vasıtalardan kod, resurs yaki metin köçürme; açıq şartnamelerden, derslıklerden ve közetilgen davranıştan faydalan, ve qaysı çeşmeni qullanğanıñnı ayt (bak: `CLEANROOM.md`).

1. `docs/issues/` (yaki onıñ GitHub issue'sı) ağından bir vazife saylap, onı alğanıñnı yorumda ayt. `good first issue` etiketli vazifeler proyekt aqqında evelden bilgi talap etmey.
2. Qur ve sına: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Qoşqan yaki tüzetken er davranış içün sınav qoş. Sınavlar tarmaqqa yaki hususiy dosyelerge muhtac olmamalı; nümune malümatnı sınavnıñ içinde yarat.
4. Parser'ler ve emniyetsiz kirdini oquğan er şey asla panic yapmamalı: onıñ yerine hata qaytar.
5. Er yañı modul içün `CLEANROOM.md` içindeki menşe cedveline bir satır qoş (qaysı açıq çeşmeni ketkeni).
6. Qullanıcığa körünğen özgerişlerni `CHANGELOG.md` içinde qayd et. Hüjjetler README boru hattını sekiz tilde ketkeler (İngliz, Romen, Fransuz, İtalyan, İspan, Portugal, Alman, Macar); tercime tüzetmesi hoş qarşılanğan hisse qoşuvdır.
7. Commit'ler: qısqa emir şeklinde başlıq, imzalanğan (`git commit -s`, Developer Certificate of Origin). Emniyet meseleleri: `SECURITY.md` bak (hususiy surette, açıq issue'da degil).
