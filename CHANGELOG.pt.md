# Registo de alterações

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · **Português** · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Formato: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Não lançado]

## [0.1.0-alpha.2] - 2026-12-26

### Adicionado
- `antena check-update`: pergunta a `api.github.com` se existe uma versão mais recente. Só é executado quando o escreve, indica antes o servidor contactado e não descarrega nem instala nada. Usa o `curl` do sistema; `antena-core` continua sem rede.

### Alterado
- Página publicada: endereço canónico, etiquetas de partilha (Open Graph, Twitter card), dados estruturados (JSON-LD), política de referrer, `robots.txt` e `sitemap.xml`.

## [0.1.0-alpha.1] - 2026-11-19

### Alterado
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY e CLEANROOM são agora documentos completos, numa só língua, nas oito línguas (antes eram bilingues inglês/romeno).
- README em inglês, romeno, francês, italiano, espanhol, português, alemão e húngaro: nova secção «Âmbito previsto» (derivada de `docs/issues/`) e datas ISO.

### Adicionado
- Esqueleto do workspace (0.1.0-alpha.1): `antena-core` com um módulo inicial testado, `antena-cli`, CI, documentos para colaboradores e as dez primeiras tarefas (`docs/issues/`).
