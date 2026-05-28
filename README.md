# vapor_game_engine

Easy Rust → WebAssembly 2D / 3D game engine for the browser.

A high-level layer (`Game` trait + browser runtime) on top of
[`vapor_engine`](https://github.com/GOSCHEN/vapor_engine), the underlying
WebGL2 renderer (instanced draws, depth-only shadow map, glTF loader, ray
picking).

You implement two methods — `setup` and `update` — and the runtime takes care
of the render loop, pointer/keyboard listeners, canvas resize, panic hook,
2D vs 3D camera, sprite spawning, etc.

> Until [`vapor_engine#1`](https://github.com/GOSCHEN/vapor_engine/pull/1)
> lands, this crate tracks the `feature/ortho-2d-camera` branch of
> vapor_engine (added orthographic projection + a quad mesh primitive). The
> dependency in `Cargo.toml` will flip back to plain `branch = "main"` once
> the PR is merged.

---

## Quickstart

```toml
# Cargo.toml
[package]
name = "my_game"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
vapor_game_engine = { git = "https://github.com/GOSCHEN/vapor_game_engine" }
wasm-bindgen = "0.2"
```

```rust
// src/lib.rs
use vapor_game_engine::prelude::*;

#[derive(Default)]
struct MyGame {
    cube: Option<NodeId>,
}

impl Game for MyGame {
    fn setup(&mut self, app: &mut App) {
        app.clear_color(0.04, 0.05, 0.08, 1.0);
        app.use_3d(60.0);
        app.camera_orbit(4.5, 1.8, 0.4);
        app.shadows(true);
        self.cube = Some(app.spawn_cube(Vec3::ZERO, [0.85, 0.45, 0.95, 1.0]).unwrap());
    }

    fn update(&mut self, app: &mut App) {
        if let Some(id) = self.cube {
            let t = app.time();
            app.set_rotation_euler(id, t * 0.6, t * 0.9, 0.0);
        }
    }
}

vapor_game_engine::start_game!(MyGame);
```

```html
<!-- index.html -->
<canvas id="vapor-canvas"></canvas>
<script type="module">
  import init from "./pkg/my_game.js";
  await init();
</script>
```

Build:

```powershell
rustup target add wasm32-unknown-unknown   # one-time
cargo install wasm-pack                    # one-time
wasm-pack build --target web --out-dir pkg
python -m http.server 8080
```

Open `http://localhost:8080`.

---

## 2D in 20 lines

```rust
use vapor_game_engine::prelude::*;

#[derive(Default)]
struct Game2D { player: Option<NodeId>, x: f32 }

impl Game for Game2D {
    fn setup(&mut self, app: &mut App) {
        app.use_2d(5.0);                                              // 10-units tall view
        self.player = Some(
            app.spawn_sprite(0.0, 0.0, 1.0, 1.0, [1.0, 0.4, 0.8, 1.0]).unwrap()
        );
    }
    fn update(&mut self, app: &mut App) {
        if app.key_down("ArrowLeft")  { self.x -= 4.0 * app.dt(); }
        if app.key_down("ArrowRight") { self.x += 4.0 * app.dt(); }
        if let Some(p) = self.player { app.set_position_2d(p, self.x, 0.0); }
    }
}

vapor_game_engine::start_game!(Game2D);
```

A complete 2D Pong (player vs bot) lives in `examples/2d_pong/`.

---

## Bundled examples

| dir                     | what it shows                                            |
|-------------------------|----------------------------------------------------------|
| `examples/3d_basic/`    | 3D cube + checker plane, shadows, orbit camera           |
| `examples/2d_pong/`     | Ortho camera, sprite spawn, keyboard input, full Pong    |

Build any of them with the helper scripts (which wrap `wasm-pack`):

```powershell
# Windows PowerShell
./tools/build.ps1 3d_basic            # dev build
./tools/build.ps1 3d_basic -Release   # optimized
./tools/serve.ps1 3d_basic            # http://localhost:8080
```

```bash
# bash (macOS / Linux / Git Bash)
./tools/build.sh 3d_basic
./tools/build.sh 3d_basic --release
./tools/serve.sh 3d_basic
```

---

## `App` cheat-sheet

| Area      | Methods                                                                                |
|-----------|----------------------------------------------------------------------------------------|
| Camera    | `use_2d(half_h)`, `use_3d(fov_deg)`, `camera_look_at(eye, target)`, `camera_orbit(...)` |
| Visuals   | `clear_color(r,g,b,a)`, `light(dir, color, intensity)`, `shadows(bool)`, `shadow_map_size(u32)`, `shadow_extent(half, near, far)` |
| Meshes    | `add_cube_mesh`, `add_sphere_mesh(seg)`, `add_plane_mesh(size)`, `add_quad_mesh`        |
| Materials | `add_color_material(r,g,b,a)`, `add_textured_material(...)`, `add_texture_rgba(...)`, `add_checkerboard_texture(tiles)` |
| Spawning  | `spawn_sprite(x,y,w,h,color)`, `spawn_cube(pos,color)`, `spawn(mesh, mat, pos)`, `spawn_xform(...)` |
| Mutation  | `set_position`, `set_position_2d`, `set_scale`, `set_rotation_euler`, `set_rotation_2d`, `set_visible`, `set_shadow` |
| Input     | `key_down`, `key_pressed`, `key_released`, `mouse_button`, `mouse_pressed`, `pointer_position`, `pointer_world_2d`, `wheel_delta` |
| Picking   | `pick(x, y) -> Option<NodeId>` (3D)                                                    |
| Timing    | `dt()`, `time()`                                                                       |
| Escape    | `engine()` — `&mut vapor::Engine` for glTF loads / custom mesh upload / anything else   |

`Vec2`, `Vec3`, `Vec4`, `Quat`, `Mat4` are re-exported from
[`glam`](https://crates.io/crates/glam).

Key codes follow `KeyboardEvent.code` (`"KeyW"`, `"ArrowUp"`, `"Space"`, …).

---

## How it relates to vapor_engine

`vapor_engine` is the renderer — it owns the WebGL2 backend, instancing,
shadow map, glTF loader, ray picking, etc. `vapor_game_engine` does *not*
re-implement any of that; it depends on `vapor_engine` as a git crate and
adds:

- `Game` trait + `App` ergonomics layer.
- `start_game!` macro that emits the `#[wasm_bindgen(start)]` entry.
- Browser runtime: RAF loop, pointer/key/wheel/resize listeners, DPR-aware
  canvas backing-store sync.
- 2D ergonomics on top of `vapor::Engine`'s `use_2d_camera` / `add_sprite`.

If you want the lower level, `vapor_game_engine::vapor::*` re-exports the
whole renderer, and `App::engine()` returns a mutable handle for things the
high-level API doesn't expose (e.g. `Engine::load_glb`).

---

## License

MIT OR Apache-2.0.
