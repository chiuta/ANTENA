# Journal des modifications

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · **Français** · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Non publié]

## [0.1.0-alpha.2] - 2026-12-26

### Ajouté
- `antena check-update` : demande à `api.github.com` s’il existe une version plus récente. La commande ne s’exécute que si vous la tapez, annonce d’abord l’hôte contacté et ne télécharge ni n’installe rien. Elle utilise le `curl` du système ; `antena-core` reste sans réseau.

### Modifié
- Page publiée : adresse canonique, balises de partage (Open Graph, Twitter card), données structurées (JSON-LD), politique de référent, `robots.txt` et `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Modifié
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY et CLEANROOM sont désormais des documents complets, monolingues, dans les huit langues (ils étaient bilingues anglais/roumain).
- README en anglais, roumain, français, italien, espagnol, portugais, allemand et hongrois : nouvelle section « Périmètre prévu » (dérivée de `docs/issues/`) et dates ISO.

### Ajouté
- Squelette de workspace (0.1.0-alpha.1) : `antena-core` avec un module de départ testé, `antena-cli`, CI, documents pour les contributeurs et les dix premières tâches (`docs/issues/`).
