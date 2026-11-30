# Contributing — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · **Romani čhib** · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · [Esperanto](CONTRIBUTING.eo.md) · [Latina](CONTRIBUTING.la.md)

Najis tuke so ažutines. ANTENA si jekh korkoro implementuime proekto: ma kopiisar kod, assets vaj text katar aver instrumentura; kames katar publike specifikaciji, lila vaś e sikljovipe thaj dikhlo kerdipe, thaj phen savo izvor ginjan (dikh `CLEANROOM.md`).

1. Alav jekh buti andar `docs/issues/` (vaj lakro GitHub issue) thaj phen ando komentar kaj lea la. E butja so si markime `good first issue` na mangen angluno džanipe le proektoso.
2. Build thaj test: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Thov jekh test vaś sa so thos vaj sastares. E testurja na trebuj te mangen network access vaj privat file; kero e sample data ando test korkoro.
4. E parserurja thaj sa so cital na pačivale inputura ni kana te na kerel panic: te del jekh greša ande lesko than.
5. Thov jekh rig ando provenance tabelo ando `CLEANROOM.md` vaś sa nevo modulo (savo publiko izvor sikavel).
6. Phen e paruvimata so dikhel o istemalniko ando `CHANGELOG.md`. E dokumentacija džal pala o README pipeline ando oxto čhiba (anglikano, rumunikano, fransuzikano, italikano, spanjolikano, portugalikano, nemcikano, ungrikano); jekh sastaripe le prevodoso si baro kamimos.
7. Commits: cino imperativo subject, signed off (`git commit -s`, Developer Certificate of Origin). Sigurnosne problemi: dikh `SECURITY.md` (privat, na ande publiko issue).
