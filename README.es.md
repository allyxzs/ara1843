<p align="center"><img src="assets/demo.gif" alt="ARA 1843 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1843 logo" width="120"></p>

# ARA 1843 — Planificador de Autobús Nocturno

**Comodidad nocturna, paradas, ventana real de sueño y hora de llegada — elige el autobús en el que sí puedes dormir.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1843/actions/workflows/ci.yml/badge.svg)

## Qué hace

Overnight bus comfort, stops and arrival planner. Funciona totalmente en tu máquina (solo 127.0.0.1), solo biblioteca estándar, cero dependencias, sin nube, sin telemetría. Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada; README en los tres idiomas.

- Ventana del autobús nocturno
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1843](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Rust, standard library only.

```bash
./bin/ara1843 demo
./bin/ara1843 plan exemplo/routes.json
./bin/ara1843 grafico assets/grafico.svg
./bin/ara1843 serve   # http://127.0.0.1:18430
make check
```

## Demo determinista

```text
ARA 1843 — Night Bus Planner (demo, 2026-12-18)
- Aurora Express         dep 21:30 → arr 07:00 · 9.5h · 2 stops · sleep ~6.6h · comfort 75.43/100 · price 189.00
- Via Láctea             dep 22:15 → arr 09:15 · 11.0h · 4 stops · sleep ~7.2h · comfort 39.00/100 · price 129.00
- Coruja Sul             dep 20:45 → arr 04:45 · 8.0h · 1 stops · sleep ~5.8h · comfort 64.43/100 · price 215.00
- Madrugada Bus          dep 23:00 → arr 06:30 · 7.5h · 3 stops · sleep ~4.9h · comfort 23.29/100 · price 99.00
best comfort Aurora Express 75.43 · cheapest Madrugada Bus 99.00 · most sleep Via Láctea 7.2h
```

## Entrada de ejemplo

[`exemplo/routes.json`](exemplo/routes.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1843","porta":18430}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/plan` | analiza tu JSON (mismo formato del ejemplo) |

## Pruebas

```bash
make check   # tests (incl. EN/PT/ES coverage) + demo + chart diff
```

## Privacidad

Tus datos nunca salen de la máquina: el servidor escucha solo en 127.0.0.1 y no hace peticiones externas.

## Límites honestos

El espacio, la reclinación y las paradas son datos del operador y varían por vehículo; confirma horarios antes de viajar.

## Licencia

MIT — ver [LICENSE](LICENSE).
