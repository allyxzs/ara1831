# ARA 1831 · Roteiro de Tour Gastronômico

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1831 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1831 logo" width="96" align="left">

**Rota de degustação por barracas de mercado: trechos a pé, janelas de abertura, orçamento e apetite numa linha do tempo.**

<br clear="left">

![ARA 1831 interface](assets/print.png)

## O que faz

- **Rota de degustação cronometrada** — trechos a pé, espera pela abertura e alertas de barraca fechada, parada a parada.
- **Orçamento e apetite** — custo e kcal totais contra seus tetos, com nota da rota de 0 a 100.
- **Destaque de barracas** — toldos ao longo da rota; toque numa barraca para ver chegada e saída.
- **Trilingual interface** — English (default), Portuguese and Spanish, complete in all three, selector + saved preference. / Interface completa em EN/PT/ES. / Interfaz completa en EN/PT/ES.

![Nota por parada, gerada pelo próprio agente](assets/grafico.svg)

## Exemplo real (demo determinística)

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

## Como rodar

```console
./bin/ara1831 demo                      # deterministic offline demo
./bin/ara1831 route exemplo/plano.json   # plan your own JSON
./bin/ara1831 grafico assets/grafico.svg
./bin/ara1831 serve                     # http://127.0.0.1:18310
```

Depois abra o endereço `http://127.0.0.1:18310` impresso. A interface é completa em inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva em `localStorage`.

## API local

`GET /api/health` → JSON de saúde · `GET /api/demo` → entrada demo + plano · `POST /api/plan` → plano para o seu JSON (mesmo formato de `exemplo/plano.json`).

## Testes

`make check` roda a suíte completa (regras do núcleo, dicionários trilíngues com o mesmo conjunto de chaves, READMEs linkados), confere `assets/grafico.svg` byte a byte contra o comando `grafico` e roda a demo mais o arquivo de exemplo.

## Privacidade

Tudo roda na sua máquina, só em `127.0.0.1`: sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão). Seus dados nunca saem da máquina.

## Limites honestos

Limites honestos: horários, preços e calorias são os valores que você informa; barracas mudam cardápio e horário sem aviso. Confirme no local e cuide das alergias por conta própria — este planejador não confere ingredientes.

## Licença

MIT — veja [LICENSE](LICENSE).
