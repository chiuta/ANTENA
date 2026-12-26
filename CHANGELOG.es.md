# Registro de cambios

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · **Español** · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Formato: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Sin publicar]

## [0.1.0-alpha.2] - 2026-12-26

### Añadido
- `antena check-update`: pregunta a `api.github.com` si hay una versión más reciente. Solo se ejecuta cuando usted lo escribe, indica antes a qué servidor se conecta y no descarga ni instala nada. Usa el `curl` del sistema; `antena-core` sigue sin red.

### Cambiado
- Página publicada: dirección canónica, etiquetas para compartir (Open Graph, Twitter card), datos estructurados (JSON-LD), política de referente, `robots.txt` y `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Cambiado
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY y CLEANROOM son ahora documentos completos, en un solo idioma, en los ocho idiomas (antes eran bilingües inglés/rumano).
- README en inglés, rumano, francés, italiano, español, portugués, alemán y húngaro: nueva sección «Alcance previsto» (derivada de `docs/issues/`) y fechas ISO.

### Añadido
- Esqueleto del workspace (0.1.0-alpha.1): `antena-core` con un módulo inicial probado, `antena-cli`, CI, documentos para colaboradores y las diez primeras tareas (`docs/issues/`).
