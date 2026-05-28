//! Glob-import target for game code.
//!
//! ```ignore
//! use vapor_game_engine::prelude::*;
//! ```

pub use crate::app::{App, MaterialId, MeshId, NodeId, TextureId};
pub use crate::game::{run_game, Game};
pub use vapor::camera::{Camera, Projection};
pub use vapor::math::{Mat3, Mat4, Quat, Vec2, Vec3, Vec4, PI, TAU};
pub use wasm_bindgen::JsValue;
