<p align="center"><img src="assets/demo.gif" alt="ARA 1259 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1259 logo" width="120"></p>

# ARA 1259 — Simulador de Fluxo de Caixa

**Sliders de cenários de entradas, saídas e choques — antes de o mês apertar.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1259/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1259 simula o fluxo de caixa mensal a partir de saldo inicial, entradas, saídas, taxas de crescimento e um choque pontual. Mostra saldo final e mínimo, meses negativos, totais e compara cenários base, otimista e pessimista lado a lado.

- Sliders laranja de cenários: arraste entradas, saídas, crescimento e choque, resultado ao vivo
- Comparação base / otimista / pessimista com fôlego em meses
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1259](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, standard library only)

```bash
./bin/ara1259 demo
./bin/ara1259 simulate exemplo/cenario.json
./bin/ara1259 grafico assets/grafico.svg
./bin/ara1259 serve   # http://127.0.0.1:12590
make check
```

## Demo determinística

```text
ARA 1259 — Cash Flow Simulator (demo, 2026-12-17)
- base         closing   56838.82  minimum   20000.00  negative 0  runway 12 months
- optimistic   closing  102880.40  minimum   20000.00  negative 0  runway 12 months
- pessimistic  closing     968.30  minimum     966.81  negative 0  runway 12 months
base totals: inflow 241417.62 · outflow 196578.80 · 12 months
```

## Entrada de exemplo

[`exemplo/cenario.json`](exemplo/cenario.json) — Dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1259","porta":12590}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/simulate` | análise principal (corpo JSON como o exemplo) |

## Testes

```bash
make check
```

Os testes cobrem o núcleo, o formato da API local e a interface trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor, preferência salva, três READMEs linkados).

## Privacidade

Roda só em 127.0.0.1, só biblioteca padrão, sem rede externa, sem CDN, sem telemetria. Seus números nunca saem desta máquina.

## Limites honestos

Apoio de simulação e organização apenas: não substitui contador, advogado ou consultor financeiro, e os dados fictícios da demo nada provam sobre um negócio real. Confira os números nos documentos-fonte antes de decidir.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
