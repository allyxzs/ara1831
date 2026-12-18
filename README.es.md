# ARA 1831 · Ruta de Tour Gastronómico

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1831 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1831 logo" width="96" align="left">

**Ruta de degustación por puestos de mercado: tramos a pie, horarios de apertura, presupuesto y apetito en una línea de tiempo.**

<br clear="left">

![ARA 1831 interface](assets/print.png)

## Qué hace

- **Ruta de degustación cronometrada** — tramos a pie, espera de apertura y alertas de puesto cerrado, parada a parada.
- **Presupuesto y apetito** — coste y kcal totales contra tus topes, con nota de ruta de 0 a 100.
- **Destacado de puestos** — toldos a lo largo de la ruta; toca un puesto para ver llegada y salida.
- **Trilingual interface** — English (default), Portuguese and Spanish, complete in all three, selector + saved preference. / Interface completa em EN/PT/ES. / Interfaz completa en EN/PT/ES.

![Nota por parada, generada por el propio agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1831 demo
ARA 1831 Food Tour Route Planner — demo (fictional data) (2026-12-18)
Score: 83.3/100 · Finish 13:38 · Total 188 min
Summary: 82 · 2210
Stops:
  10:36→10:56 Casa do Pão de Queijo (score 100) 8 · 320 kcal
  11:05→11:30 Barraca da Dona Lúcia (score 100) 14 · 450 kcal
  11:42→12:02 Empório Serra Alta (score 100) 18 · 280 kcal
  12:09→12:24 Doces da Vovó Rita (score 100) 9 · 390 kcal
  12:34→12:54 Café Torra Clara (score 100) 11 · 150 kcal
  13:08→13:38 Feira do Peixe Frito (score 90) 22 · 620 kcal
Alert: over_budget — 
Alert: over_kcal — 
Recommendations: trim_stops, share_portions, book_ahead
```

## Cómo ejecutarlo

```console
./bin/ara1831 demo                      # deterministic offline demo
./bin/ara1831 route exemplo/plano.json   # plan your own JSON
./bin/ara1831 grafico assets/grafico.svg
./bin/ara1831 serve                     # http://127.0.0.1:18310
```

Luego abre la dirección `http://127.0.0.1:18310` impresa. La interfaz es completa en inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada en `localStorage`.

## API local

`GET /api/health` → JSON de salud · `GET /api/demo` → entrada demo + plan · `POST /api/plan` → plan para tu JSON (mismo formato que `exemplo/plano.json`).

## Pruebas

`make check` ejecuta la suite completa (reglas del núcleo, diccionarios trilingües con el mismo conjunto de claves, READMEs enlazados), verifica `assets/grafico.svg` byte a byte contra el comando `grafico` y ejecuta la demo más el archivo de ejemplo.

## Privacidad

Todo funciona en tu máquina, solo en `127.0.0.1`: sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar). Tus datos nunca salen de la máquina.

## Límites honestos

Límites honestos: horarios, precios y calorías son los valores que tú introduces; los puestos cambian menú y horario sin aviso. Confirma en el lugar y cuida las alergias por tu cuenta: este planificador no revisa ingredientes.

## Licencia

MIT — ver [LICENSE](LICENSE).
