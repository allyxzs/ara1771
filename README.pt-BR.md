# ARA 1771 — Darts Score Calculator

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1771 logo">

> Rotas de fechamento, médias de três dardos e ritmo das visitas — na linha de lançamento, offline.

## O que faz

Darts checkout routes and averages calculator. Edite o JSON da perna: pontos restantes, visitas e tentativas de fechamento, depois calcule.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (determinística, offline)

```text
remaining 121 | route T15 T20 D8 | bogey false
3-dart average 107.75 over 8 visits | best 180 | 100+ visits 4
checkout 33.3%
```

## Como rodar

```sh
./bin/ara1771 serve
# open http://127.0.0.1:17710
./bin/ara1771 demo
./bin/ara1771 checkout exemplo/leg.json
./bin/ara1771 grafico assets/grafico.svg
```

Rust, standard library only, zero dependencies. Interface in English (default), Portuguese and Spanish — switch with the EN/PT/ES pills; the choice is saved in localStorage.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1771","porta":17710}` · `GET /api/demo` · `POST /api/checkout` com o JSON de `exemplo/leg.json`.

## Testes

```sh
cargo test
make check
```

## Privacidade

Local em primeiro lugar: o servidor escuta só em `127.0.0.1:17710`, sem telemetria, sem CDN e sem chamada externa. Seus dados ficam na sua máquina; o único armazenamento no navegador é a preferência de idioma.

## Limites honestos

As rotas assumem saída em double padrão; confira o formato da sua liga antes da partida.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
