<p align="center"><img src="assets/demo.gif" alt="ARA 1847 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1847 logo" width="360"></p>

# ARA 1847 — Guía de Telecabinas y Funiculares

**Pendiente, colas y miradores — ¿vale la pena la subida?**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1847/actions/workflows/ci.yml/badge.svg)

## Qué hace

Compara telecabinas, góndolas y funiculares que describes: desnivel, longitud, minutos de viaje y cola, precio, capacidad por hora y nota del mirador se convierten en pendiente, velocidad vertical, tiempo total y nota de la subida (0–100).

- Cabina de telecabina sobre la cresta
- Pendiente y velocidad vertical calculadas
- Tiempo de cola contado en el total, con avisos
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1847](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust (cargo), no external crates)

```bash
./bin/ara1847 demo
./bin/ara1847 guide exemplo/rides.json
./bin/ara1847 grafico assets/grafico.svg
./bin/ara1847 serve   # http://127.0.0.1:18470
make check
```

## Demo determinista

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

## Pruebas

`make check` ejecuta las pruebas (cálculos del núcleo, diccionarios i18n con claves idénticas en EN/PT/ES, enlaces de los README, salud del servidor), regenera el gráfico con diff byte a byte y ejecuta la demo y el ejemplo.

## Privacidad

Se ejecuta solo en `127.0.0.1:18470`. Sin llamadas de red, sin CDN, sin telemetría; tus números nunca salen de la máquina.

## Límites honestos

Solo ayuda de planificación: sin paradas por viento, mantenimiento ni colas en vivo. El tiempo en la montaña cambia rápido — consulta al operador antes de subir.

## Licencia

MIT © 2026 allyxzs
