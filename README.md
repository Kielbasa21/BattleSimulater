# BattleSimulater (Rust + WebAssembly)

On the `rust-wasm` branch, the battle simulation engine has been ported from JavaScript to a zero-dependency Rust crate compiled to WebAssembly (`battlesim.wasm`). The WebGL2 renderer, UI, and input remain in `index.html`, reading simulation state directly from WASM linear memory with zero copying per frame.

## Run in the browser

Because browsers block `fetch()` of `.wasm` files from `file://`, serve this folder over HTTP:

```sh
python3 -m http.server 8000
```

Then open <http://localhost:8000>.

## Rebuild `battlesim.wasm`

```sh
rustup target add wasm32-unknown-unknown   # one-time
cargo test                                  # native Rust tests
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/battlesim.wasm ./battlesim.wasm
```

## Layout

- `src/data.rs` — constants, weapon/shield/armour/helmet/mount tables, `pick_kit`, `build_gear`
- `src/sim.rs` — full simulation (`Sim`, spatial grid, goal field, combat, missiles, capsule collisions, AI)
- `src/lib.rs` — C-ABI/WASM exports and zero-copy buffer pointer getters
- `battlesim.wasm` — compiled release WebAssembly binary (~145 KB)
- `index.html` — WebGL2 renderer, HUD, and thin WASM wrapper
