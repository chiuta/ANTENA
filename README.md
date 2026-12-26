# ANTENA — NEC-2-compatible wire antenna solver (method of moments) with a browser front end.

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Version: 0.1.0-alpha.2 · Last updated: 2026-12-26

🌐 https://antena.chiuta.ro

## Status

Early skeleton (pre-alpha): the workspace builds and the tests pass in CI. Every planned feature is an open task in `docs/issues/`.

## Planned scope

- Parsing of the remaining NEC-2 cards (CM, CE, GE, EX, FR, RP, EN) and geometry validation.
- Method of moments for thin wires: impedance matrix fill and a linear solver.
- Half-wave dipole input impedance checked against published values.
- Radiation pattern (RP card), gain in dBi, and a perfect ground by the image method.
- NEC-2-style text report plus JSON, and a WebAssembly build with a canvas viewer for geometry and 2D patterns.

None of this is implemented yet: each item is an open task in `docs/issues/`.

## Build and test

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Check for a new version

```bash
cargo run -p antena-cli -- check-update
```

This is the only command that uses the network, and only when you type it: it asks `api.github.com` whether a newer version exists (GitHub sees your IP address), prints the answer and downloads or installs nothing. It needs `curl`.

## Contribute

Read `CONTRIBUTING.md`, pick a task labelled `good first issue` from `docs/issues/` and open a pull request. No contribution is too small: a table row, a test or a translation counts.

## Independent implementation

Written from public specifications and textbooks; no third-party source code is copied (see `CLEANROOM.md`).

## License

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Support

Trade-free: no tracking, no ads. If it is useful, you can support the author: https://buymeacoffee.com/echo.of.the.strings

## Calitate și securitate

Verificări rulate local (18 dec. 2026):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings și cargo test --workspace: ok (toolchain stable 1.97.0).
- `cargo audit`: rulat, 0 vulnerabilități — vezi secțiunea „Audit dependențe” de mai jos; dependențele sunt urmărite și prin Dependabot.
- Calitatea paginii `index.html`, măsurată cu Lighthouse 12.8.2 (emulare mobilă, rețea 4G încetinită, server local fără compresie): **Performanță 97 · Accesibilitate 100 · Bune practici 100 · SEO 92**. Singurul audit picat este `robots-txt`: CSP-ul strict (`default-src 'none'`, fără `connect-src`) împiedică Lighthouse să descarce `robots.txt`; CSP-ul nu a fost relaxat pentru scor. Aceleași cifre apar în dialogul „Calitate și securitate” al aplicației (`index.html?calitate` sau `#calitate`).
- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).

## Audit dependențe

Verificat la 18 dec. 2026 cu `cargo audit` 0.23.0, față de baza de advisory-uri RustSec (1662 advisory-uri, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock`: **0 vulnerabilități, 0 avertismente** (cod de ieșire 0).
- 2 crate-uri scanate: propriile `antena-core` și `antena-cli` ale workspace-ului. `Cargo.lock` nu conține dependențe din crates.io sau git, deci nu era nimic de actualizat (`cargo update` nu a fost necesar) și nu există upgrade-uri majore în așteptare.
- Rezultatul acoperă doar `Cargo.lock`-ul actual: rulează din nou `cargo audit -f Cargo.lock` la fiecare dependență adăugată sau actualizată.
