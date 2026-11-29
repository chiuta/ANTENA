# ANTENA — Solucionador de antenas de hilo compatible con NEC-2 (método de momentos), con interfaz en el navegador.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versión: 0.1.0-alpha.1 · Última actualización: 2026-11-22

🌐 https://antena.chiuta.ro

## Estado

Esqueleto inicial (pre-alfa): el workspace compila y las pruebas pasan en CI. Cada función prevista es una tarea abierta en `docs/issues/`.

## Alcance previsto

- Lectura de las tarjetas NEC-2 restantes (CM, CE, GE, EX, FR, RP, EN) y validación de la geometría.
- Método de los momentos para hilos delgados: llenado de la matriz de impedancias y resolutor lineal.
- Impedancia de entrada del dipolo de media onda comprobada con valores publicados.
- Diagrama de radiación (tarjeta RP), ganancia en dBi y suelo perfecto por el método de las imágenes.
- Informe de texto al estilo NEC-2 más JSON, y compilación WebAssembly con visor canvas para la geometría y los diagramas 2D.

Nada de esto está implementado todavía: cada punto es una tarea abierta en `docs/issues/`.

## Ejemplos clásicos (modelo analítico de referencia)

`antena example dipole|yagi3|jpole MHZ [--svg ARCHIVO]` muestra las dimensiones, la impedancia de entrada, la directividad y la relación frente/espalda, y escribe los diagramas polares de los planos E y H como SVG. El modelo (dipolos con corriente sinusoidal, método de la f.e.m. inducida) se comprueba en las pruebas con resultados analíticos conocidos; `docs/VALIDATION.md` indica qué está validado y qué no.

## Compilar y probar

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
cargo run -p antena-cli -- example yagi3 144 --svg yagi3.svg
```

## Contribuir

Lee `CONTRIBUTING.md`, elige una tarea con la etiqueta `good first issue` en `docs/issues/` y abre un pull request. Ninguna contribución es demasiado pequeña: una fila de tabla, una prueba o una traducción cuentan.

## Implementación independiente

Escrita a partir de especificaciones públicas y manuales; no se ha copiado código fuente de terceros (véase `CLEANROOM.md`).

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Apoyo

Trade-free: sin rastreo ni publicidad. Si te resulta útil, puedes apoyar al autor: https://buymeacoffee.com/echo.of.the.strings
