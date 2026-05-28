//! Minimal 3D demo: a spinning, colored cube on a checker-board ground with
//! shadows and an orbiting camera. ~30 lines of game logic.

use vapor_game_engine::prelude::*;

#[derive(Default)]
struct Demo {
    cube: Option<NodeId>,
}

impl Game for Demo {
    fn setup(&mut self, app: &mut App) {
        app.clear_color(0.04, 0.05, 0.08, 1.0);
        app.use_3d(60.0);
        app.camera_orbit(4.5, 1.8, 0.4);
        app.light(Vec3::new(-0.4, -1.0, -0.3), Vec3::new(1.0, 0.97, 0.92), 1.2);
        app.shadows(true);
        app.shadow_map_size(2048);
        app.shadow_extent(10.0, 1.0, 30.0);

        // Ground.
        let plane = app.add_plane_mesh(20.0).unwrap();
        let tex = app.add_checkerboard_texture(8).unwrap();
        let ground_mat = app.add_textured_material(0.9, 0.9, 0.95, 1.0, tex);
        let ground = app.spawn(plane, ground_mat, Vec3::new(0.0, -0.55, 0.0));
        app.set_shadow(ground, false, true);

        // Hero cube.
        self.cube = Some(
            app.spawn_cube(Vec3::ZERO, [0.85, 0.45, 0.95, 1.0])
                .unwrap(),
        );
    }

    fn update(&mut self, app: &mut App) {
        if let Some(id) = self.cube {
            let t = app.time();
            app.set_rotation_euler(id, t * 0.6, t * 0.9, 0.0);
        }
    }
}

vapor_game_engine::start_game!(Demo);
