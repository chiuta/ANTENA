# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

## [0.1.0-alpha.2] - 2026-12-26

### Added
- `antena check-update`: asks `api.github.com` whether a newer version exists. It runs only when you type it, says beforehand which host it contacts, and downloads or installs nothing. It uses the system `curl`; `antena-core` stays free of networking.

### Changed
- Published page: canonical address, sharing tags (Open Graph, Twitter card), structured data (JSON-LD), a referrer policy, `robots.txt` and `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Added
- Workspace skeleton (0.1.0-alpha.1): `antena-core` with a tested starting module, `antena-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).
