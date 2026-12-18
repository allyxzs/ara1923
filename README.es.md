<p align="center"><img src="assets/demo.gif" alt="ARA 1923 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1923 logo" width="120"></p>

# ARA 1923 — Tea Ceremony Notebook

**Temperatura del agua, hoja y tiempo para cada té — puntuado como cuaderno de ceremonia.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1923/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1923 es un cuaderno local de tés: lista tus tés con tipo, dosis de hoja, agua, temperatura, tiempo de infusión e infusiones planeadas y puntúa cada preparación contra la ventana clásica de esa familia, arma el cronograma de reinfusiones (cada una más larga que la anterior), estima la cafeína a lo largo de las infusiones y anota qué ajustar.

- Tetera con rizos de vapor animados y tus tazas
- Siete familias: verde, blanco, oolong, negro, pu-erh, matcha, herbal
- Puntuación por té desde las ventanas de temperatura, tiempo y dosis
- Cronograma de reinfusiones y estimación de cafeína por infusión
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1923](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1923 demo
./bin/ara1923 steep exemplo/cha.json
./bin/ara1923 grafico assets/grafico.svg
./bin/ara1923 serve   # http://127.0.0.1:19230
make check
```

## Demo determinista

```text
ARA 1923 — Tea Ceremony Notebook (demo, 2026-12-18)
Sencha           green   4 g / 200 ml · 75 C · steep 60 -> 90 -> 135 s · 3 infusions · caffeine ~31 mg · score 100/100
Silver Needle    white   3 g / 200 ml · 80 C · steep 120 -> 180 -> 270 s · 3 infusions · caffeine ~26 mg · score 100/100
Assam            black   3 g / 250 ml · 98 C · steep 210 -> 315 s · 2 infusions · caffeine ~43 mg · score 100/100
Tie Guan Yin     oolong  5 g / 150 ml · 92 C · steep 45 -> 68 -> 101 -> 152 s · 4 infusions · caffeine ~44 mg · score 97/100
best 100/100 · average 99.3/100 · 12 infusions · total caffeine ~143 mg (estimate)
```

## Entrada de ejemplo

[`exemplo/cha.json`](exemplo/cha.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1923","porta":19230}` — comprobación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/steep` | análisis principal (cuerpo JSON) |

## Pruebas

```bash
make check
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:19230`, sin red externa, sin CDN, sin telemetría. Tus datos nunca salen de tu máquina.

## Límites honestos

Límites honestos: las ventanas de temperatura/tiempo son puntos de partida clásicos — mandan la hoja y el gusto personal. La cafeína es una estimación gruesa y varía mucho; si importa para tu salud, pregunta a un profesional. Las infusiones herbales no son medicina.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
