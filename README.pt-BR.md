<p align="center"><img src="assets/demo.gif" alt="ARA 1923 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1923 logo" width="120"></p>

# ARA 1923 — Tea Ceremony Notebook

**Temperatura da água, folha e tempo para cada chá — pontuado como caderno de cerimônia.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1923/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1923 é um caderno local de chás: liste seus chás com tipo, dose de folha, água, temperatura, tempo de infusão e infusões planejadas e ele pontua cada preparo contra a janela clássica daquela família, monta o cronograma de reinfusões (cada uma mais longa que a anterior), estima a cafeína ao longo das infusões e anota o que ajustar.

- Bule com espirais de vapor animadas e suas xícaras
- Sete famílias: verde, branco, oolong, preto, pu-erh, matcha, herbal
- Pontuação por chá a partir das janelas de temperatura, tempo e dose
- Cronograma de reinfusões e estimativa de cafeína por infusão
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1923](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1923 demo
./bin/ara1923 steep exemplo/cha.json
./bin/ara1923 grafico assets/grafico.svg
./bin/ara1923 serve   # http://127.0.0.1:19230
make check
```

## Demo determinística

```text
ARA 1923 — Tea Ceremony Notebook (demo, 2026-12-18)
Sencha           green   4 g / 200 ml · 75 C · steep 60 -> 90 -> 135 s · 3 infusions · caffeine ~31 mg · score 100/100
Silver Needle    white   3 g / 200 ml · 80 C · steep 120 -> 180 -> 270 s · 3 infusions · caffeine ~26 mg · score 100/100
Assam            black   3 g / 250 ml · 98 C · steep 210 -> 315 s · 2 infusions · caffeine ~43 mg · score 100/100
Tie Guan Yin     oolong  5 g / 150 ml · 92 C · steep 45 -> 68 -> 101 -> 152 s · 4 infusions · caffeine ~44 mg · score 97/100
best 100/100 · average 99.3/100 · 12 infusions · total caffeine ~143 mg (estimate)
```

## Entrada de exemplo

[`exemplo/cha.json`](exemplo/cha.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1923","porta":19230}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/steep` | análise principal (corpo JSON) |

## Testes

```bash
make check
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:19230`, sem rede externa, sem CDN, sem telemetria. Seus dados nunca saem da sua máquina.

## Limites honestos

Limites honestos: janelas de temperatura/tempo são pontos de partida clássicos — qualidade da folha e gosto pessoal mandam. Cafeína é estimativa grosseira e varia muito; se cafeína importa para sua saúde, pergunte a um profissional. Infusões herbais não são remédio.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
