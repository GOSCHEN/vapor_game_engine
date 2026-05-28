//! Vapor Game Engine — easy Rust → WebAssembly 2D / 3D game engine.
//!
//! High-level `Game` trait + browser runtime built on the
//! [`vapor`](https://github.com/GOSCHEN/vapor_engine) WebGL2 renderer.
//!
//! ```ignore
//! use vapor_game_engine::prelude::*;
//!
//! #[derive(Default)]
//! struct MyGame { cube: Option<NodeId> }
//!
//! impl Game for MyGame {
//!     fn setup(&mut self, app: &mut App) {
//!         app.use_3d(60.0);
//!         self.cube = Some(app.spawn_cube(Vec3::ZERO, [0.85, 0.45, 0.95, 1.0]).unwrap());
//!     }
//!     fn update(&mut self, app: &mut App) {
//!         if let Some(id) = self.cube {
//!             app.set_rotation_euler(id, app.time() * 0.6, app.time() * 0.9, 0.0);
//!         }
//!     }
//! }
//!
//! vapor_game_engine::start_game!(MyGame);
//! ```

pub mod app;
pub mod game;
pub mod prelude;

pub use app::App;
pub use game::{run_game, Game};

// Re-export the underlying renderer so downstream crates can reach low-level
// bits (`vapor_game_engine::vapor::camera`, `::vapor::mesh::cube`, etc.) without
// taking a separate dependency.
pub use vapor;
