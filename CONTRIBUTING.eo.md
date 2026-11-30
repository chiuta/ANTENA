# Kontribuado — ANTENA

[English](CONTRIBUTING.md) · [Română](CONTRIBUTING.ro.md) · [Français](CONTRIBUTING.fr.md) · [Italiano](CONTRIBUTING.it.md) · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt.md) · [Deutsch](CONTRIBUTING.de.md) · [Magyar](CONTRIBUTING.hu.md) · [Українська](CONTRIBUTING.uk.md) · [Romani čhib](CONTRIBUTING.rmy.md) · [Türkçe](CONTRIBUTING.tr.md) · [Qırımtatarca](CONTRIBUTING.crh.md) · [Русский](CONTRIBUTING.ru.md) · [Српски](CONTRIBUTING.sr.md) · [Slovenčina](CONTRIBUTING.sk.md) · [Български](CONTRIBUTING.bg.md) · [Hrvatski](CONTRIBUTING.hr.md) · [Ελληνικά](CONTRIBUTING.el.md) · [ייִדיש](CONTRIBUTING.yi.md) · [Čeština](CONTRIBUTING.cs.md) · [Polski](CONTRIBUTING.pl.md) · [Հայերեն](CONTRIBUTING.hy.md) · [Русиньскый язык](CONTRIBUTING.rue.md) · [Shqip](CONTRIBUTING.sq.md) · [Македонски](CONTRIBUTING.mk.md) · **Esperanto** · [Latina](CONTRIBUTING.la.md)

Dankon pro la helpo. ANTENA estas sendepende realigita projekto: ne kopiu kodon, rimedojn aŭ tekston el aliaj iloj; laboru laŭ publikaj specifoj, lernolibroj kaj observita konduto, kaj diru, kiun fonton vi uzis (vidu `CLEANROOM.md`).

1. Elektu taskon el `docs/issues/` (aŭ ĝia GitHub-problemo) kaj diru en komento, ke vi prenas ĝin. Taskoj etikeditaj `good first issue` ne postulas antaŭan scion pri la projekto.
2. Konstruu kaj testu: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
3. Aldonu teston por ĉiu konduto, kiun vi aldonas aŭ riparas. Testoj ne rajtas bezoni retan aliron nek privatajn dosierojn; konstruu specimenajn datumojn en la testo mem.
4. Analiziloj kaj ĉio, kio legas nefidindan enigon, neniam rajtas panikiĝi: redonu eraron anstataŭe.
5. Aldonu unu linion al la proveneca tabelo en `CLEANROOM.md` por ĉiu nova modulo (kiun publikan fonton ĝi sekvas).
6. Notu uzanto-videblajn ŝanĝojn en `CHANGELOG.md`. La dokumentaro sekvas la README-procezon en ok lingvoj (angla, rumana, franca, itala, hispana, portugala, germana, hungara); korekto de traduko estas bonvena kontribuo.
7. Enmetoj (commits): mallonga imperativa temlinio, subskribita (`git commit -s`, Developer Certificate of Origin). Sekurecaj problemoj: vidu `SECURITY.md` (private, ne en publika problemraporto).
