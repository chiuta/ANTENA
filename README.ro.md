# ANTENA — Solver de antene filare compatibil NEC-2 (metoda momentelor), cu interfață în browser.

[English](README.md) · **Română** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versiune: 0.1.0-alpha.2 · Ultima actualizare: 2026-12-26

🌐 https://antena.chiuta.ro

## Stare

Schelet timpuriu (pre-alfa): workspace-ul se compilează, iar testele trec în CI. Fiecare funcție planificată este o sarcină deschisă în `docs/issues/`.

## Domeniu planificat

- Citirea cardurilor NEC-2 rămase (CM, CE, GE, EX, FR, RP, EN) și validarea geometriei.
- Metoda momentelor pentru fire subțiri: umplerea matricei de impedanțe și un rezolvitor liniar.
- Impedanța de intrare a dipolului în semiundă, verificată față de valori publicate.
- Diagrama de radiație (cardul RP), câștig în dBi și sol perfect prin metoda imaginii.
- Raport text în stil NEC-2 plus JSON și o versiune WebAssembly cu vizualizator pe canvas pentru geometrie și diagrame 2D.

Nimic din asta nu este implementat încă: fiecare punct este o sarcină deschisă în `docs/issues/`.

## Compilare și testare

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Verificarea unei versiuni noi

```bash
cargo run -p antena-cli -- check-update
```

Este singura comandă care folosește rețeaua și doar când o scrii tu: întreabă `api.github.com` dacă există o versiune mai nouă (GitHub îți vede adresa IP), afișează răspunsul și nu descarcă și nu instalează nimic. Are nevoie de `curl`.

## Contribuie

Citește `CONTRIBUTING.md`, alege o sarcină etichetată `good first issue` din `docs/issues/` și deschide un pull request. Nicio contribuție nu e prea mică: un rând de tabel, un test sau o traducere contează.

## Implementare independentă

Scrisă pornind de la specificații publice și manuale; nu s-a copiat cod sursă de la terți (vezi `CLEANROOM.md`).

<!-- fff:quality:start -->
## Calitate și securitate

**Lighthouse** (2026-12-18; v12.8.2; emulare mobilă, server local fără compresie): performanță 97 · accesibilitate 100 · bune practici 100 · SEO 92.

Scorurile au fost măsurate pe un server local fără compresie; pe alte servere rezultatele pot diferi.

**Pagina de calitate în direct:** adăugați `?calitate` la adresa paginii (sau `#calitate` după ea) pentru a vedea cercurile scorurilor, verificările de performanță măsurate în propriul browser și verificările de securitate (HTTPS, Content-Security-Policy, cookie-uri, gazde ale terților și altele).

- **Content-Security-Policy:** pagina declară o politică strictă pentru scripturi, care nu permite nici `unsafe-inline`, nici `unsafe-eval`.
- **Nicio conexiune externă declarată:** pagina nu declară nicio gazdă către care să se conecteze (egress: none).
- **Raportarea vulnerabilităților:** vezi `SECURITY.md`.
- **Actualizări ale dependențelor:** Dependabot este activat (`.github/dependabot.yml`).

Detaliile ultimelor verificări (formatare, linting, teste, audit al dependențelor) se găsesc în README-ul principal.
<!-- fff:quality:end -->

## Licență

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Sprijin

Trade-free: fără urmărire, fără reclame. Dacă ți-e de folos, poți sprijini autorul: https://buymeacoffee.com/echo.of.the.strings
