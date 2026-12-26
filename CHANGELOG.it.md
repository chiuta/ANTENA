# Registro delle modifiche

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · **Italiano** · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Formato: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Non rilasciato]

## [0.1.0-alpha.2] - 2026-12-26

### Aggiunto
- `antena check-update`: chiede ad `api.github.com` se esiste una versione più recente. Viene eseguito solo quando lo si digita, indica prima quale host contatta e non scarica né installa nulla. Usa il `curl` di sistema; `antena-core` resta senza rete.

### Modificato
- Pagina pubblicata: indirizzo canonico, tag di condivisione (Open Graph, Twitter card), dati strutturati (JSON-LD), una politica sui referrer, `robots.txt` e `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Modificato
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY e CLEANROOM sono ora documenti completi, in una sola lingua, in tutte e otto le lingue (prima erano bilingui inglese/rumeno).
- README in inglese, rumeno, francese, italiano, spagnolo, portoghese, tedesco e ungherese: nuova sezione «Ambito previsto» (derivata da `docs/issues/`) e date ISO.

### Aggiunto
- Scheletro del workspace (0.1.0-alpha.1): `antena-core` con un modulo iniziale testato, `antena-cli`, CI, documenti per i contributori e i primi dieci compiti (`docs/issues/`).
