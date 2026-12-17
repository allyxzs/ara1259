<p align="center"><img src="assets/demo.gif" alt="ARA 1259 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1259 logo" width="120"></p>

# ARA 1259 — Simulador de Flujo de Caja

**Controles de escenarios de entradas, salidas y choques — antes de que el mes apriete.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1259/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1259 simula el flujo de caja mensual desde un saldo inicial, entradas, salidas, tasas de crecimiento y un choque puntual. Muestra saldo final y mínimo, meses negativos, totales y compara escenarios base, optimista y pesimista lado a lado.

- Controles naranjas de escenarios: arrastra entradas, salidas, crecimiento y choque, resultado en vivo
- Comparación base / optimista / pesimista con margen en meses
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1259](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, standard library only)

```bash
./bin/ara1259 demo
./bin/ara1259 simulate exemplo/cenario.json
./bin/ara1259 grafico assets/grafico.svg
./bin/ara1259 serve   # http://127.0.0.1:12590
make check
```

## Demo determinista

```text
ARA 1259 — Cash Flow Simulator (demo, 2026-12-17)
- base         closing   56838.82  minimum   20000.00  negative 0  runway 12 months
- optimistic   closing  102880.40  minimum   20000.00  negative 0  runway 12 months
- pessimistic  closing     968.30  minimum     966.81  negative 0  runway 12 months
base totals: inflow 241417.62 · outflow 196578.80 · 12 months
```

## Entrada de ejemplo

[`exemplo/cenario.json`](exemplo/cenario.json) — Datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1259","porta":12590}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/simulate` | análisis principal (cuerpo JSON como el ejemplo) |

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo, el formato de la API local y la interfaz trilingüe (diccionarios EN/PT/ES con las mismas claves, selector, preferencia guardada, tres README enlazados).

## Privacidad

Funciona solo en 127.0.0.1, solo biblioteca estándar, sin red externa, sin CDN, sin telemetría. Tus números nunca salen de esta máquina.

## Límites honestos

Solo apoyo de simulación y organización: no sustituye a un contador, abogado o asesor financiero, y los datos ficticios de la demo no prueban nada sobre un negocio real. Verifica las cifras en los documentos fuente antes de decidir.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
