# ARA 1771 — Darts Score Calculator

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1771 logo">

> Rutas de cierre, promedios de tres dardos y ritmo de visitas — en la línea de tiro, sin conexión.

## Qué hace

Darts checkout routes and averages calculator. Edita el JSON de la manga: puntos restantes, visitas y intentos de cierre, luego calcula.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (determinista, sin conexión)

```text
remaining 121 | route T15 T20 D8 | bogey false
3-dart average 107.75 over 8 visits | best 180 | 100+ visits 4
checkout 33.3%
```

## Cómo ejecutarlo

```sh
./bin/ara1771 serve
# open http://127.0.0.1:17710
./bin/ara1771 demo
./bin/ara1771 checkout exemplo/leg.json
./bin/ara1771 grafico assets/grafico.svg
```

Rust, standard library only, zero dependencies. Interface in English (default), Portuguese and Spanish — switch with the EN/PT/ES pills; the choice is saved in localStorage.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1771","porta":17710}` · `GET /api/demo` · `POST /api/checkout` con el JSON de `exemplo/leg.json`.

## Pruebas

```sh
cargo test
make check
```

## Privacidad

Local primero: el servidor escucha solo en `127.0.0.1:17710`, sin telemetría, sin CDN y sin llamadas externas. Tus datos quedan en tu máquina; el único almacenamiento del navegador es la preferencia de idioma.

## Límites honestos

Las rutas asumen salida en doble estándar; revisa el formato de tu liga antes del partido.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
