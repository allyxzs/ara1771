# ARA 1771 — Darts Score Calculator

[Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1771 logo">

> Checkout routes, three-dart averages and visit rhythm — at the oche, offline.

## What it does

Darts checkout routes and averages calculator. Edit the leg JSON: remaining score, visit totals and checkout attempts, then calculate.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (deterministic, offline)

```text
remaining 121 | route T15 T20 D8 | bogey false
3-dart average 107.75 over 8 visits | best 180 | 100+ visits 4
checkout 33.3%
```

## Run it

```sh
./bin/ara1771 serve
# open http://127.0.0.1:17710
./bin/ara1771 demo
./bin/ara1771 checkout exemplo/leg.json
./bin/ara1771 grafico assets/grafico.svg
```

Rust, standard library only, zero dependencies. Interface in English (default), Portuguese and Spanish — switch with the EN/PT/ES pills; the choice is saved in localStorage.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1771","porta":17710}` · `GET /api/demo` · `POST /api/checkout` with the JSON shown in `exemplo/leg.json`.

## Tests

```sh
cargo test
make check
```

## Privacy

Local-first: the server binds only to `127.0.0.1:17710`, there is no telemetry, no CDN and no external network call. Your notebook data stays on your machine; the only browser storage is the language preference.

## Honest limits

Routes assume standard double-out rules; check your league format before a match.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
