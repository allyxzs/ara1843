<p align="center"><img src="assets/demo.gif" alt="ARA 1843 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1843 logo" width="120"></p>

# ARA 1843 — Planejador de Ônibus Noturno

**Conforto noturno, paradas, janela real de sono e horário de chegada — escolha o ônibus em que dá para dormir.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1843/actions/workflows/ci.yml/badge.svg)

## O que faz

Overnight bus comfort, stops and arrival planner. Roda inteiramente na sua máquina (só 127.0.0.1), só biblioteca padrão, zero dependências, sem nuvem, sem telemetria. Interface trilíngue EN (padrão) / PT / ES com preferência salva; READMEs nos três idiomas.

- Janela do ônibus noturno
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1843](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Rust, standard library only.

```bash
./bin/ara1843 demo
./bin/ara1843 plan exemplo/routes.json
./bin/ara1843 grafico assets/grafico.svg
./bin/ara1843 serve   # http://127.0.0.1:18430
make check
```

## Demo determinística

```text
ARA 1843 — Night Bus Planner (demo, 2026-12-18)
- Aurora Express         dep 21:30 → arr 07:00 · 9.5h · 2 stops · sleep ~6.6h · comfort 75.43/100 · price 189.00
- Via Láctea             dep 22:15 → arr 09:15 · 11.0h · 4 stops · sleep ~7.2h · comfort 39.00/100 · price 129.00
- Coruja Sul             dep 20:45 → arr 04:45 · 8.0h · 1 stops · sleep ~5.8h · comfort 64.43/100 · price 215.00
- Madrugada Bus          dep 23:00 → arr 06:30 · 7.5h · 3 stops · sleep ~4.9h · comfort 23.29/100 · price 99.00
best comfort Aurora Express 75.43 · cheapest Madrugada Bus 99.00 · most sleep Via Láctea 7.2h
```

## Entrada de exemplo

[`exemplo/routes.json`](exemplo/routes.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1843","porta":18430}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | analisa seu JSON (mesmo formato do exemplo) |

## Testes

```bash
make check   # tests (incl. EN/PT/ES coverage) + demo + chart diff
```

## Privacidade

Seus dados nunca saem da máquina: o servidor escuta só em 127.0.0.1 e não faz requisições externas.

## Limites honestos

Espaço entre poltronas, reclinação e paradas são dados da operadora e variam por veículo; confirme horários antes de viajar.

## Licença

MIT — veja [LICENSE](LICENSE).
