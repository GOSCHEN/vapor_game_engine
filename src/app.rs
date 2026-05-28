//! High-level wrapper around [`vapor::Engine`] aimed at game code.
//!
//! `App` is what your [`crate::Game`] implementation talks to: spawn
//! sprites/meshes, read input, drive the camera, query frame timing. The
//! browser-side wiring (RAF loop, event listeners) is handled by
//! [`crate::run_game`].

use std::collections::HashSet;

use vapor::math::{Quat, Vec2, Vec3, Vec4};
use vapor::Engine;
use wasm_bindgen::JsValue;

/// Handle to a mesh uploaded to the renderer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct MeshId(pub usize);

/// Handle to a material registered with the renderer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct MaterialId(pub usize);

/// Handle to a scene node (drawable instance).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct NodeId(pub u32);

/// Handle to an uploaded texture.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct TextureId(pub usize);

pub struct App {
    pub(crate) engine: Engine,
    /// Cached unit-quad mesh used by `spawn_sprite`.
    quad_mesh: Option<MeshId>,
    /// Cached unit-cube mesh used by `spawn_cube`.
    cube_mesh: Option<MeshId>,
    dt: f32,
    time: f32,
    /// Keys held last frame (so we can derive "just pressed / just released").
    prev_keys: HashSet<String>,
    /// Snapshot of keys at the *start* of the current frame.
    cur_keys: HashSet<String>,
    prev_buttons: u8,
    cur_buttons: u8,
}

impl App {
    pub fn new(canvas_id: &str) -> Result<Self, JsValue> {
        let mut engine = Engine::new(canvas_id, None)?;
        engine.resize();
        Ok(Self {
            engine,
            quad_mesh: None,
            cube_mesh: None,
            dt: 0.0,
            time: 0.0,
            prev_keys: HashSet::new(),
            cur_keys: HashSet::new(),
            prev_buttons: 0,
            cur_buttons: 0,
        })
    }

    // --- Frame loop hooks (driven by `run_game`) ---

    pub(crate) fn begin_frame(&mut self, dt: f32) {
        self.dt = dt;
        self.time += dt;
        self.prev_keys = std::mem::take(&mut self.cur_keys);
        self.cur_keys = self.engine.input().keys.clone();
        self.prev_buttons = self.cur_buttons;
        self.cur_buttons = self.engine.input().buttons;
    }

    pub(crate) fn render(&mut self) -> Result<(), JsValue> {
        self.engine.render(self.dt)
    }

    pub(crate) fn resize(&mut self) {
        self.engine.resize();
    }

    /// Escape hatch: drop down to the low-level renderer for anything the
    /// high-level API doesn't expose (glTF loading, custom mesh upload, …).
    pub fn engine(&mut self) -> &mut Engine {
        &mut self.engine
    }

    // --- Time ---

    /// Seconds elapsed since the previous frame, clamped by the runtime to ≤ 0.1.
    pub fn dt(&self) -> f32 {
        self.dt
    }

    /// Wall-clock seconds since the game started.
    pub fn time(&self) -> f32 {
        self.time
    }

    // --- Canvas / camera ---

    pub fn canvas_size(&self) -> Vec2 {
        let (w, h) = self.engine.canvas_size();
        Vec2::new(w, h)
    }

    pub fn aspect(&self) -> f32 {
        let (w, h) = self.engine.canvas_size();
        if h > 0.0 {
            w / h
        } else {
            1.0
        }
    }

    /// Switch to 2D mode: orthographic camera, vertical extent of `2 *
    /// half_height` world units. Shadows auto-disabled.
    pub fn use_2d(&mut self, half_height: f32) {
        self.engine.use_2d_camera(half_height);
    }

    /// Switch to 3D mode: perspective camera with the given vertical FOV.
    pub fn use_3d(&mut self, fov_deg: f32) {
        self.engine.use_3d_camera(fov_deg);
    }

    pub fn camera_look_at(&mut self, eye: Vec3, target: Vec3) {
        self.engine.disable_orbit();
        let cam = self.engine.camera_mut();
        cam.position = eye;
        cam.target = target;
    }

    /// Enable orbiting demo camera (3D only). `speed` is radians/sec.
    pub fn camera_orbit(&mut self, radius: f32, height: f32, speed: f32) {
        self.engine.set_orbit(radius, height, speed);
        self.engine.enable_orbit(true);
    }

    pub fn clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.engine.set_clear_color(r, g, b, a);
    }

    // --- Lighting / shadows (3D) ---

    pub fn light(&mut self, dir: Vec3, color: Vec3, intensity: f32) {
        self.engine.set_light_direction(dir.x, dir.y, dir.z);
        self.engine
            .set_light_color(color.x, color.y, color.z, intensity);
    }

    pub fn shadows(&mut self, enabled: bool) {
        self.engine.enable_shadows(enabled);
    }

    pub fn shadow_map_size(&mut self, size: u32) {
        self.engine.set_shadow_map_size(size);
    }

    pub fn shadow_extent(&mut self, half_size: f32, z_near: f32, z_far: f32) {
        self.engine.set_shadow_extent(half_size, z_near, z_far);
    }

    // --- Mesh / material registration ---

    pub fn add_cube_mesh(&mut self) -> Result<MeshId, JsValue> {
        self.engine.add_cube_mesh().map(MeshId)
    }

    pub fn add_sphere_mesh(&mut self, segments: u32) -> Result<MeshId, JsValue> {
        self.engine.add_sphere_mesh(segments).map(MeshId)
    }

    pub fn add_plane_mesh(&mut self, size: f32) -> Result<MeshId, JsValue> {
        self.engine.add_plane_mesh(size).map(MeshId)
    }

    pub fn add_quad_mesh(&mut self) -> Result<MeshId, JsValue> {
        self.engine.add_quad_mesh().map(MeshId)
    }

    pub fn add_color_material(&mut self, r: f32, g: f32, b: f32, a: f32) -> MaterialId {
        MaterialId(self.engine.add_material(r, g, b, a, -1))
    }

    pub fn add_textured_material(
        &mut self,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
        texture: TextureId,
    ) -> MaterialId {
        MaterialId(self.engine.add_material(r, g, b, a, texture.0 as i32))
    }

    pub fn add_texture_rgba(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<TextureId, JsValue> {
        self.engine
            .add_texture_rgba(width, height, rgba)
            .map(TextureId)
    }

    pub fn add_checkerboard_texture(&mut self, tiles: u32) -> Result<TextureId, JsValue> {
        self.engine.add_checkerboard_texture(tiles).map(TextureId)
    }

    // --- Spawning ---

    /// Spawn a colored 2D sprite (axis-aligned rectangle) at world-space `(x, y)`.
    /// `w` and `h` are the rectangle's extents in world units.
    pub fn spawn_sprite(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: [f32; 4],
    ) -> Result<NodeId, JsValue> {
        let mesh = match self.quad_mesh {
            Some(m) => m,
            None => {
                let m = self.add_quad_mesh()?;
                self.quad_mesh = Some(m);
                m
            }
        };
        let mat = self.add_color_material(color[0], color[1], color[2], color[3]);
        Ok(NodeId(self.engine.add_sprite(mesh.0, mat.0, x, y, w, h)))
    }

    /// Spawn a colored unit cube at `pos`. Uses an internal cached cube mesh.
    pub fn spawn_cube(&mut self, pos: Vec3, color: [f32; 4]) -> Result<NodeId, JsValue> {
        let mesh = match self.cube_mesh {
            Some(m) => m,
            None => {
                let m = self.add_cube_mesh()?;
                self.cube_mesh = Some(m);
                m
            }
        };
        let mat = self.add_color_material(color[0], color[1], color[2], color[3]);
        Ok(self.spawn(mesh, mat, pos))
    }

    /// Spawn a node from an existing mesh + material at `pos`, unit scale, no rotation.
    pub fn spawn(&mut self, mesh: MeshId, material: MaterialId, pos: Vec3) -> NodeId {
        NodeId(self.engine.add_node(
            mesh.0, material.0, pos.x, pos.y, pos.z, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0,
        ))
    }

    /// Spawn with full transform control.
    pub fn spawn_xform(
        &mut self,
        mesh: MeshId,
        material: MaterialId,
        pos: Vec3,
        rot: Quat,
        scale: Vec3,
    ) -> NodeId {
        let q = rot.to_array();
        NodeId(self.engine.add_node(
            mesh.0, material.0, pos.x, pos.y, pos.z, scale.x, scale.y, scale.z, q[0], q[1], q[2],
            q[3],
        ))
    }

    pub fn clear_scene(&mut self) {
        self.engine.clear_nodes();
    }

    // --- Node mutation ---

    pub fn set_position(&mut self, node: NodeId, pos: Vec3) {
        self.engine.set_node_translation(node.0, pos.x, pos.y, pos.z);
    }

    pub fn set_position_2d(&mut self, node: NodeId, x: f32, y: f32) {
        self.engine.set_node_translation(node.0, x, y, 0.0);
    }

    pub fn set_scale(&mut self, node: NodeId, scale: Vec3) {
        self.engine.set_node_scale(node.0, scale.x, scale.y, scale.z);
    }

    pub fn set_rotation_euler(&mut self, node: NodeId, x: f32, y: f32, z: f32) {
        self.engine.set_node_rotation_euler(node.0, x, y, z);
    }

    /// Convenience: rotate a 2D sprite around its Z axis (in radians).
    pub fn set_rotation_2d(&mut self, node: NodeId, radians: f32) {
        self.engine.set_node_rotation_euler(node.0, 0.0, 0.0, radians);
    }

    pub fn set_visible(&mut self, node: NodeId, visible: bool) {
        self.engine.set_node_visible(node.0, visible);
    }

    pub fn set_shadow(&mut self, node: NodeId, cast: bool, receive: bool) {
        self.engine.set_node_shadow(node.0, cast, receive);
    }

    // --- Input ---

    /// Held down right now.
    pub fn key_down(&self, code: &str) -> bool {
        self.cur_keys.contains(code)
    }

    /// Transitioned from up → down between previous and current frame.
    pub fn key_pressed(&self, code: &str) -> bool {
        self.cur_keys.contains(code) && !self.prev_keys.contains(code)
    }

    /// Transitioned from down → up between previous and current frame.
    pub fn key_released(&self, code: &str) -> bool {
        !self.cur_keys.contains(code) && self.prev_keys.contains(code)
    }

    pub fn mouse_button(&self, btn: u8) -> bool {
        self.cur_buttons & (1 << btn) != 0
    }

    pub fn mouse_pressed(&self, btn: u8) -> bool {
        let mask = 1u8 << btn;
        (self.cur_buttons & mask != 0) && (self.prev_buttons & mask == 0)
    }

    pub fn pointer_position(&self) -> Vec2 {
        self.engine.input().pointer
    }

    /// Pointer in NDC (-1..1, y-up).
    pub fn pointer_ndc(&self) -> Vec2 {
        self.engine.input().pointer_ndc
    }

    /// Pointer in world space (only meaningful in 2D / ortho mode — projects
    /// the NDC point onto z=0).
    pub fn pointer_world_2d(&self) -> Vec2 {
        let ndc = self.engine.input().pointer_ndc;
        let cam = self.engine.camera();
        let inv = cam.view_proj().inverse();
        let p = inv * Vec4::new(ndc.x, ndc.y, 0.0, 1.0);
        let w = if p.w.abs() > 1e-6 { p.w } else { 1.0 };
        Vec2::new(p.x / w, p.y / w)
    }

    /// Returns Some(node id) if a node lies under `point_px` (CSS pixels). 3D only.
    pub fn pick(&self, x: f32, y: f32) -> Option<NodeId> {
        let id = self.engine.pick(x, y);
        if id < 0 {
            None
        } else {
            Some(NodeId(id as u32))
        }
    }

    pub fn wheel_delta(&self) -> f32 {
        self.engine.input().wheel
    }
}
