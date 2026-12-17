<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1079" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1079" width="120"></p>

# ARA 1079 — Laboratório de Pontes

**Arraste carga, vão e vento e veja o tabuleiro flexionar — flecha, tensão e utilização estimadas, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1079/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1079 é um laboratório de pontes para cenários e experimentos: a partir de carga (t), vão (m) e vento (km/h), um modelo simplificado e determinístico estima a flecha (mm), a tensão (MPa) e a utilização (%), classifica o veredito (confortável / atenção / perto do limite / acima do limite), aponta o fator dominante e sugere os próximos passos do experimento.

- Sliders principais de carga, vão e vento com um tabuleiro estaiado esquemático cuja curva de flecha reage ao vivo
- Experimentos prontos clicáveis para carregar, além dos seus cenários em JSON
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## O modelo simplificado

A flecha cresce com a carga e com o cubo do vão (comportamento clássico de viga), mais uma parcela lateral de vento que cresce com o quadrado da velocidade. A tensão estimada cresce com carga × vão mais um termo de vento. A utilização é o pior entre tensão ÷ 355 MPa (referência comum de escoamento do aço) e flecha ÷ (vão ÷ 250, referência comum de serviço).

## Interface

![ARA 1079](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, zero crates externas)

```bash
./bin/ara1079 demo
./bin/ara1079 simulate exemplo/cenarios.json
./bin/ara1079 grafico assets/grafico.svg
./bin/ara1079 serve   # http://127.0.0.1:10790
make check
```

A CLI também aceita `--lang en|pt|es` nos títulos da demo/simulação.

## Demo determinística

```text
ARA 1079 — Bridge Lab (demo, 2026-12-17)
- Overload Test          load  90.0 t span  50.0 m wind 110.0 km/h deflection  247.96 mm stress  474.2 MPa utilisation 133.58% over_limit
- Serra Azul Viaduct     load  70.0 t span  48.0 m wind  90.0 km/h deflection  170.59 mm stress  352.2 MPa utilisation  99.21% near_limit
- Vale Verde Crossing    load  45.0 t span  38.0 m wind  65.0 km/h deflection   54.47 mm stress  179.4 MPa utilisation  50.55% comfortable
5 scenarios · mean utilisation 78.94% · 1 over limit · worst Overload Test
Educational model only — not structural design.
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Faixas: `load_t` 0–200, `span_m` 5–120, `wind_kmh` 0–200.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1079","porta":10790}` |
| GET | `/api/demo` | simulação demo determinística |
| POST | `/api/simulate` | simula `{"scenarios":[...]}` ou um único `{"load_t":...,"span_m":...,"wind_kmh":...}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:10790`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este é um **modelo educacional com coeficientes inventados**. Ele **não** substitui cálculo estrutural, inspeção nem engenheiro responsável — nunca dimensione, aprove ou libere uma ponte real a partir destes números. Projeto real segue normas, combinações de carga, materiais, fundações e responsabilidade profissional.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
