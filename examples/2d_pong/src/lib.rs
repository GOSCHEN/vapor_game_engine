//! Classic Pong, 2D. Player on the left (W/S), bot on the right.

use vapor_game_engine::prelude::*;

const HALF_HEIGHT: f32 = 5.0;
const PADDLE_W: f32 = 0.3;
const PADDLE_H: f32 = 1.8;
const BALL_SIZE: f32 = 0.25;
const PADDLE_SPEED: f32 = 7.0;
const BALL_BASE_SPEED: f32 = 6.0;

#[derive(Default)]
struct Pong {
    player: Option<NodeId>,
    bot: Option<NodeId>,
    ball: Option<NodeId>,
    player_y: f32,
    bot_y: f32,
    ball_pos: Vec2,
    ball_vel: Vec2,
    score_player: u32,
    score_bot: u32,
    arena_half_w: f32,
}

impl Pong {
    fn reset_ball(&mut self, to_left: bool) {
        self.ball_pos = Vec2::ZERO;
        let dir_x = if to_left { -1.0 } else { 1.0 };
        let dir_y = if (self.score_player + self.score_bot) % 2 == 0 {
            0.4
        } else {
            -0.4
        };
        self.ball_vel = Vec2::new(dir_x, dir_y).normalize() * BALL_BASE_SPEED;
    }
}

impl Game for Pong {
    fn setup(&mut self, app: &mut App) {
        app.clear_color(0.03, 0.04, 0.07, 1.0);
        app.use_2d(HALF_HEIGHT);
        self.arena_half_w = HALF_HEIGHT * app.aspect();

        // Background midline (decorative).
        let _line = app
            .spawn_sprite(0.0, 0.0, 0.04, HALF_HEIGHT * 2.0, [0.1, 0.12, 0.2, 1.0])
            .unwrap();

        self.player = Some(
            app.spawn_sprite(
                -self.arena_half_w + 0.5,
                0.0,
                PADDLE_W,
                PADDLE_H,
                [0.6, 0.9, 1.0, 1.0],
            )
            .unwrap(),
        );
        self.bot = Some(
            app.spawn_sprite(
                self.arena_half_w - 0.5,
                0.0,
                PADDLE_W,
                PADDLE_H,
                [1.0, 0.6, 0.55, 1.0],
            )
            .unwrap(),
        );
        self.ball = Some(
            app.spawn_sprite(0.0, 0.0, BALL_SIZE, BALL_SIZE, [1.0, 1.0, 1.0, 1.0])
                .unwrap(),
        );

        self.reset_ball(false);
    }

    fn update(&mut self, app: &mut App) {
        let dt = app.dt();
        // Recompute arena half-width every frame so paddles snap to the canvas
        // after a window resize.
        self.arena_half_w = HALF_HEIGHT * app.aspect();

        // Player input.
        if app.key_down("KeyW") || app.key_down("ArrowUp") {
            self.player_y += PADDLE_SPEED * dt;
        }
        if app.key_down("KeyS") || app.key_down("ArrowDown") {
            self.player_y -= PADDLE_SPEED * dt;
        }
        let limit = HALF_HEIGHT - PADDLE_H * 0.5;
        self.player_y = self.player_y.clamp(-limit, limit);

        // Bot: simple proportional tracking with capped speed.
        let target = self.ball_pos.y;
        let diff = target - self.bot_y;
        let step = diff.signum() * (PADDLE_SPEED * 0.85 * dt).min(diff.abs());
        self.bot_y = (self.bot_y + step).clamp(-limit, limit);

        // Ball motion + walls.
        self.ball_pos += self.ball_vel * dt;
        if self.ball_pos.y > HALF_HEIGHT - BALL_SIZE * 0.5 {
            self.ball_pos.y = HALF_HEIGHT - BALL_SIZE * 0.5;
            self.ball_vel.y = -self.ball_vel.y.abs();
        }
        if self.ball_pos.y < -HALF_HEIGHT + BALL_SIZE * 0.5 {
            self.ball_pos.y = -HALF_HEIGHT + BALL_SIZE * 0.5;
            self.ball_vel.y = self.ball_vel.y.abs();
        }

        // Paddle collisions.
        let player_x = -self.arena_half_w + 0.5;
        let bot_x = self.arena_half_w - 0.5;
        if self.ball_vel.x < 0.0
            && (self.ball_pos.x - player_x).abs() < (PADDLE_W + BALL_SIZE) * 0.5
            && (self.ball_pos.y - self.player_y).abs() < (PADDLE_H + BALL_SIZE) * 0.5
        {
            self.ball_vel.x = self.ball_vel.x.abs();
            let off = (self.ball_pos.y - self.player_y) / (PADDLE_H * 0.5);
            self.ball_vel.y += off * 2.0;
            self.ball_vel = self.ball_vel.normalize() * (self.ball_vel.length() + 0.4);
        }
        if self.ball_vel.x > 0.0
            && (self.ball_pos.x - bot_x).abs() < (PADDLE_W + BALL_SIZE) * 0.5
            && (self.ball_pos.y - self.bot_y).abs() < (PADDLE_H + BALL_SIZE) * 0.5
        {
            self.ball_vel.x = -self.ball_vel.x.abs();
            let off = (self.ball_pos.y - self.bot_y) / (PADDLE_H * 0.5);
            self.ball_vel.y += off * 2.0;
            self.ball_vel = self.ball_vel.normalize() * (self.ball_vel.length() + 0.4);
        }

        // Score.
        if self.ball_pos.x < -self.arena_half_w {
            self.score_bot += 1;
            self.reset_ball(false);
        } else if self.ball_pos.x > self.arena_half_w {
            self.score_player += 1;
            self.reset_ball(true);
        }

        // Push state to GPU nodes.
        if let Some(p) = self.player {
            app.set_position_2d(p, -self.arena_half_w + 0.5, self.player_y);
        }
        if let Some(b) = self.bot {
            app.set_position_2d(b, self.arena_half_w - 0.5, self.bot_y);
        }
        if let Some(ball) = self.ball {
            app.set_position_2d(ball, self.ball_pos.x, self.ball_pos.y);
        }
    }
}

vapor_game_engine::start_game!(Pong);
