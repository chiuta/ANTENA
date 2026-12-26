# ANTENA — Solveur d'antennes filaires compatible NEC-2 (méthode des moments), avec interface navigateur.

[English](README.md) · [Română](README.ro.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Version : 0.1.0-alpha.2 · Dernière mise à jour : 2026-12-26

🌐 https://antena.chiuta.ro

## État

Squelette précoce (pré-alpha) : le workspace compile et les tests passent en CI. Chaque fonctionnalité prévue est une tâche ouverte dans `docs/issues/`.

## Périmètre prévu

- Lecture des cartes NEC-2 restantes (CM, CE, GE, EX, FR, RP, EN) et validation de la géométrie.
- Méthode des moments pour fils minces : remplissage de la matrice d’impédances et solveur linéaire.
- Impédance d’entrée du dipôle demi-onde vérifiée par rapport à des valeurs publiées.
- Diagramme de rayonnement (carte RP), gain en dBi et sol parfait par la méthode des images.
- Rapport texte de style NEC-2 plus JSON, et version WebAssembly avec visionneuse canvas pour la géométrie et les diagrammes 2D.

Rien de tout cela n’est encore implémenté : chaque point est une tâche ouverte dans `docs/issues/`.

## Compiler et tester

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## Contribuer

Lisez `CONTRIBUTING.md`, choisissez une tâche étiquetée `good first issue` dans `docs/issues/` et ouvrez une pull request. Aucune contribution n'est trop petite : une ligne de table, un test ou une traduction comptent.

## Implémentation indépendante

Écrite à partir de spécifications publiques et de manuels ; aucun code source tiers n'a été copié (voir `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualité et sécurité

**Lighthouse** (2026-12-18 ; v12.8.2 ; émulation mobile, serveur local sans compression) : performance 97 · accessibilité 100 · bonnes pratiques 100 · SEO 92.

Les scores ont été mesurés sur un serveur local sans compression ; sur d'autres hébergements, les résultats peuvent différer.

**Page qualité en direct :** ajoutez `?calitate` à l'adresse de la page (ou `#calitate` après celle-ci) pour voir les cercles de score, les contrôles de performance mesurés dans votre propre navigateur et les contrôles de sécurité (HTTPS, Content-Security-Policy, cookies, hôtes tiers et plus encore).

- **Content-Security-Policy :** la page déclare une politique stricte pour les scripts, qui n'autorise ni `unsafe-inline` ni `unsafe-eval`.
- **Aucune connexion externe déclarée :** la page ne déclare aucun hôte sortant (egress: none).
- **Signalement des vulnérabilités :** voir `SECURITY.md`.
- **Mises à jour des dépendances :** Dependabot est activé (`.github/dependabot.yml`).

Le détail des derniers contrôles (formatage, linting, tests, audit des dépendances) figure dans le README principal.
<!-- fff:quality:end -->

## Licence

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Soutien

Trade-free : ni pistage ni publicité. Si cela vous est utile, vous pouvez soutenir l'auteur : https://buymeacoffee.com/echo.of.the.strings
