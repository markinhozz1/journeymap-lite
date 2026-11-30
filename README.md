# JourneyMap Lite

Reimplementação limpa em Rust, no espírito do JourneyMap / JourneyMap WebMap, para o [Horizon](https://github.com/rdbtCVS/horizon) (commit `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`).

## Estrutura

- `crates/journeymap-lite-core`: regras puras (`#![forbid(unsafe_code)]`), sem dependência do jogo — coordenadas dimensionais e regiões 512x512, gerenciamento de waypoints e pontos de morte, grade de superfície explorada, renderização de minimapa ASCII e payloads JSON compatíveis com as rotas do JourneyMap WebMap (`/status`, `/data/world`, `/data/player`, `/data/waypoints`, `/polygons`, `/tiles`).
- `mod/`: camada WASM (`journeymap_lite`) para o Horizon, com registro do bloco `journeymap_lite:waypoint_beacon`, item `journeymap_lite:atlas`, comandos `/jm status`, `/jm map`, `/jm wp add|list|remove|tp`, captura automática de ponto de morte em `player_died` e amostragem de superfície em `server_tick`.
- `crates/hmod-load`: validador offline do `.hmod` e checagem de duplicação de `BlockPart`.

## Testes

```bash
cargo test --workspace
cargo clippy --all-targets -- -D warnings
```
