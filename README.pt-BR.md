<p align="center"><img src="assets/demo.gif" alt="ARA 1847 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1847 logo" width="360"></p>

# ARA 1847 — Guia de Teleféricos e Funiculares

**Inclinação, filas e mirantes — a subida vale a pena?**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1847/actions/workflows/ci.yml/badge.svg)

## O que faz

Compara teleféricos, gôndolas e funiculares que você descreve: desnível, comprimento, minutos de viagem e fila, preço, capacidade por hora e nota do mirante viram inclinação, velocidade vertical, tempo total e nota da subida (0–100).

- Cabine de teleférico sobre a crista da montanha
- Inclinação e velocidade vertical calculadas
- Tempo de fila contado no total, com alertas
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1847](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust (cargo), no external crates)

```bash
./bin/ara1847 demo
./bin/ara1847 guide exemplo/rides.json
./bin/ara1847 grafico assets/grafico.svg
./bin/ara1847 serve   # http://127.0.0.1:18470
make check
```

## Demo determinística

```text
ARA 1847 — Cable Car and Funicular Guide (demo, 2026-12-18)
- Old Town Funicular        57.3  140 m rise · 44% grade · €6        320 m line · ride 4 min + queue 10 min = 14 min · 35 m/min up · 600/h · viewpoint 8/10
    ! steep climb: ears will pop, keep the camera strap on
    ! funicular: cars pass mid-slope, sit facing downhill for the city reveal
- Serra Gondola             52.1  540 m rise · 21% grade · €18       2600 m line · ride 16 min + queue 5 min = 21 min · 34 m/min up · 1800/h · viewpoint 9/10
    ! top-tier viewpoint — clear morning beats golden-hour crowds
- Pico Alto Cable Car       47.2  820 m rise · 39% grade · €24       2100 m line · ride 12 min + queue 25 min = 37 min · 68 m/min up · 900/h · viewpoint 10/10
    ! top-tier viewpoint — clear morning beats golden-hour crowds
- Glacier Lift              46.0  1150 m rise · 34% grade · €39      3400 m line · ride 18 min + queue 15 min = 33 min · 64 m/min up · 700/h · viewpoint 10/10
    ! top-tier viewpoint — clear morning beats golden-hour crowds
- Harbour Sky Cabin         12.6  95 m rise · 11% grade · €15        900 m line · ride 9 min + queue 35 min = 44 min · 11 m/min up · 1200/h · viewpoint 7/10
    ! queue over 30 min — go at opening or buy the timed ticket
5 cable climbs compared · worth it first: Old Town Funicular
```

## JSON de entrada

```json
{"rides":[{"name","kind":"cable|gondola|funicular","riseM","lengthM","rideMin","queueMin","price","capacityPerHour","viewpoint":0-10}]}
```

See `exemplo/rides.json` for a complete fictional example (reference date 2026-12-18).

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara1847","porta":18470}`
- `GET /api/demo` → the deterministic demo as JSON
- `POST /api/guide` (alias `POST /api/analyze`) with the input JSON above → ranked report

## Testes

`make check` roda os testes (cálculos do núcleo, dicionários i18n com chaves idênticas em EN/PT/ES, links dos READMEs, saúde do servidor), regenera o gráfico com diff byte a byte e roda a demo e o exemplo.

## Privacidade

Roda só em `127.0.0.1:18470`. Sem chamadas de rede, sem CDN, sem telemetria; seus números nunca saem da máquina.

## Limites honestos

Apenas ajuda de planejamento: sem paradas por vento, manutenção ou filas ao vivo. O tempo na montanha muda rápido — confira a operadora antes de subir.

## Licença

MIT © 2026 allyxzs
