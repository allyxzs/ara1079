<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1079" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1079" width="120"></p>

# ARA 1079 — Laboratorio de Puentes

**Arrastra carga, luz y viento y mira cómo se flexiona el tablero: flecha, tensión y utilización estimadas, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1079/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1079 es un laboratorio de puentes para escenarios y experimentos: a partir de carga (t), luz (m) y viento (km/h), un modelo simplificado y determinístico estima la flecha (mm), la tensión (MPa) y la utilización (%), clasifica el veredicto (cómodo / atención / cerca del límite / sobre el límite), señala el factor dominante y sugiere los próximos pasos del experimento.

- Controles deslizantes principales de carga, luz y viento con un tablero atirantado esquemático cuya curva de flecha reacciona en vivo
- Experimentos listos que se cargan con un clic, además de tus escenarios en JSON
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinística sin conexión, gráfico SVG generado por el propio código

## El modelo simplificado

La flecha crece con la carga y con el cubo de la luz (comportamiento clásico de una viga), más una parte lateral de viento que crece con el cuadrado de la velocidad. La tensión estimada crece con carga × luz más un término de viento. La utilización es lo peor entre tensión ÷ 355 MPa (referencia común de fluencia del acero) y flecha ÷ (luz ÷ 250, referencia común de servicio).

## Interfaz

![ARA 1079](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutarlo localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, cero crates externas)

```bash
./bin/ara1079 demo
./bin/ara1079 simulate exemplo/cenarios.json
./bin/ara1079 grafico assets/grafico.svg
./bin/ara1079 serve   # http://127.0.0.1:10790
make check
```

La CLI también acepta `--lang en|pt|es` en los títulos de la demo/simulación.

## Demo determinística

```text
ARA 1079 — Bridge Lab (demo, 2026-12-17)
- Overload Test          load  90.0 t span  50.0 m wind 110.0 km/h deflection  247.96 mm stress  474.2 MPa utilisation 133.58% over_limit
- Serra Azul Viaduct     load  70.0 t span  48.0 m wind  90.0 km/h deflection  170.59 mm stress  352.2 MPa utilisation  99.21% near_limit
- Vale Verde Crossing    load  45.0 t span  38.0 m wind  65.0 km/h deflection   54.47 mm stress  179.4 MPa utilisation  50.55% comfortable
5 scenarios · mean utilisation 78.94% · 1 over limit · worst Overload Test
Educational model only — not structural design.
```

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Rangos: `load_t` 0–200, `span_m` 5–120, `wind_kmh` 0–200.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1079","porta":10790}` |
| GET | `/api/demo` | simulación demo determinística |
| POST | `/api/simulate` | simula `{"scenarios":[...]}` o uno solo `{"load_t":...,"span_m":...,"wind_kmh":...}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:10790`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este es un **modelo educativo con coeficientes inventados**. **No** sustituye el cálculo estructural, la inspección ni a un ingeniero responsable: nunca dimensiones, apruebes ni habilites un puente real a partir de estos números. El proyecto real sigue normas, combinaciones de carga, materiales, cimentaciones y responsabilidad profesional.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
