use macroquad::prelude::*;

fn random_vector() -> Vec2 {
    let angle = rand::gen_range(0.0, std::f32::consts::TAU);
    Vec2::new(angle.cos(), angle.sin())
}

struct Ball {
    position: Vec2,
    velocity: Vec2,
    radius: f32,
}

impl Ball {
    fn new(position: Vec2, velocity: Vec2, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
        }
    }

    fn move_ball(&mut self, delta: f32) {
        self.position += self.velocity * delta;
    }

    fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, GRAY);
    }
}

struct RectWall {
    rect: Rect,
}

impl RectWall {
    fn new(rect: Rect) -> Self {
        Self { rect }
    }

    fn draw(&self) {
        draw_rectangle(self.rect.x, self.rect.y, self.rect.w, self.rect.h, DARKGRAY);
    }
}

struct CircleWall {
    position: Vec2,
    radius: f32,
}

impl CircleWall {
    fn new(position: Vec2, radius: f32) -> Self {
        Self { position, radius }
    }

    fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, DARKGRAY);
    }
}

struct FallingBall {
    position: Vec2,
    velocity: Vec2,
    radius: f32,
    alpha: f32,
    fell: bool,
}

impl FallingBall {
    fn new(position: Vec2, velocity: Vec2, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
            alpha: 1.0,
            fell: true,
        }
    }

    fn move_ball(&mut self, dt: f32) {
        self.alpha -= dt;
        self.position += self.velocity * dt;
        if self.alpha <= 0.0 {
            self.fell = false;
        }
    }

    fn draw(&self) {
        draw_circle(
            self.position.x,
            self.position.y,
            self.radius,
            GRAY.with_alpha(self.alpha),
        );
    }
}

struct CircleHole {
    position: Vec2,
    radius: f32,
}

impl CircleHole {
    fn new(position: Vec2, radius: f32) -> Self {
        Self { position, radius }
    }

    fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, BLACK);
    }
}

struct RectHole {
    rect: Rect,
}

impl RectHole {
    fn new(rect: Rect) -> Self {
        Self { rect }
    }

    fn draw(&self) {
        draw_rectangle(self.rect.x, self.rect.y, self.rect.w, self.rect.h, BLACK);
    }
}

fn balls_collision(ball_a: &mut Ball, ball_b: &mut Ball) {
    // check collision
    let rad_sum = ball_a.radius + ball_b.radius;
    let rad_sum_sq = rad_sum * rad_sum;
    let dist_vec = ball_b.position - ball_a.position;
    let dist_sq = dist_vec.length_squared();
    if dist_sq >= rad_sum_sq {
        return;
    }
    // resolve collision
    let normal = match dist_sq {
        0.0 => random_vector(),
        _ => dist_vec.normalize(),
    };
    let depth = rad_sum - dist_sq.sqrt();
    // correct colliders
    let proportion = normal * depth * 0.5;
    ball_a.position -= proportion;
    ball_b.position += proportion;
    // apply impact
    let relative_vel = ball_b.velocity - ball_a.velocity;
    let effective_vel = relative_vel.dot(normal);
    if effective_vel > 0.0 {
        return;
    }
    let impulse = normal * effective_vel;
    ball_a.velocity += impulse;
    ball_b.velocity -= impulse;
}

fn rect_wall_collision(ball: &mut Ball, wall: &RectWall) {
    // check collision
    let closest_pos = Vec2::new(
        ball.position.x.clamp(wall.rect.left(), wall.rect.right()),
        ball.position.y.clamp(wall.rect.top(), wall.rect.bottom()),
    );
    let dist_vec = closest_pos - ball.position;
    let dist_sq = dist_vec.length_squared();
    let radius_sq = ball.radius * ball.radius;
    if dist_sq > radius_sq {
        return;
    }
    // resolving collision
    let depth = ball.radius - dist_sq.sqrt();
    let normal = dist_vec.normalize();
    // correct circle collider
    let proportion = normal * depth;
    ball.position -= proportion;
    // apply impact
    let effective_vel = ball.velocity.dot(-normal);
    if effective_vel > 0.0 {
        return;
    }
    let impulse = normal * effective_vel * 2.0;
    ball.velocity += impulse;
}

fn circle_wall_collision(ball: &mut Ball, wall: &CircleWall) {
    let dist_vec = ball.position - wall.position;
    let dist_sq = dist_vec.length_squared();
    let rad_sum = ball.radius + wall.radius;
    if dist_sq >= rad_sum * rad_sum {
        return;
    }
    let dist = dist_sq.sqrt();
    let normal = if dist == 0.0 {
        random_vector()
    } else {
        dist_vec / dist
    };
    let depth = rad_sum - dist;
    ball.position += normal * depth;
    let dot_product = ball.velocity.dot(normal);
    if dot_product < 0.0 {
        ball.velocity -= normal * dot_product * 2.0;
    }
}
fn circle_hole_collision(ball: &mut Ball, hole: &CircleHole) -> Option<FallingBall> {
    //check collision with hole
    let radius_sq = hole.radius * hole.radius;
    let dist_vec = ball.position - hole.position;
    if radius_sq <= dist_vec.length_squared() {
        return None;
    }
    // return a falling ball
    let velocity = dist_vec.normalize() * -hole.radius;
    return Some(FallingBall::new(ball.position, velocity, ball.radius));
}

fn rect_hole_collision(ball: &mut Ball, hole: &RectHole) -> Option<FallingBall> {
    //check collision with hole
    if !hole.rect.contains(ball.position) {
        return None;
    }
    // return a falling ball
    let velocity = ball.velocity.normalize() * ball.radius;
    return Some(FallingBall::new(ball.position, velocity, ball.radius));
}

#[allow(dead_code)]
pub struct Demo {
    balla: Ball,
    ballb: Ball,
    wall: RectWall,
    circle_wall: CircleWall,
    hole: CircleHole,
    precipice: RectHole,
    falling_balls: Vec<FallingBall>,
    fallen: bool,
    fallen2: bool,
}

#[allow(dead_code)]
impl Demo {
    pub fn new(_w: f32, _h: f32) -> Self {
        Self {
            balla: Ball::new(Vec2::new(100.0, 100.0), Vec2::new(190.0, 0.0), 20.0),
            ballb: Ball::new(Vec2::new(300.0, 108.0), Vec2::new(0.0, 0.0), 20.0),
            wall: RectWall::new(Rect::new(500.0, 0.0, 50.0, 137.0)),
            circle_wall: CircleWall::new(Vec2::new(395.0, 288.0), 40.0),
            hole: CircleHole::new(Vec2::new(250.0, 40.0), 30.0),
            precipice: RectHole::new(Rect::new(900.0, 0.0, 80.0, 620.0)),
            falling_balls: Vec::new(),
            fallen: false,
            fallen2: false,
        }
    }

    pub fn frame_update(&mut self, dt: f32) {
        self.falling_balls.retain(|f| f.fell);
        self.hole.draw();
        self.precipice.draw();
        if !self.fallen {
            self.balla.move_ball(dt);
        }
        if !self.fallen2 {
            self.ballb.move_ball(dt);
        }
        if !self.fallen {
            self.balla.draw();
        }
        if !self.fallen2 {
            self.ballb.draw();
        }
        for fall in self.falling_balls.iter_mut() {
            fall.move_ball(dt);
            fall.draw();
        }
        self.wall.draw();
        self.circle_wall.draw();
        balls_collision(&mut self.balla, &mut self.ballb);
        rect_wall_collision(&mut self.balla, &self.wall);
        rect_wall_collision(&mut self.ballb, &self.wall);
        circle_wall_collision(&mut self.balla, &self.circle_wall);
        circle_wall_collision(&mut self.ballb, &self.circle_wall);
        if self.fallen2 {
            return;
        }
        if let Some(falling_ball) = rect_hole_collision(&mut self.ballb, &self.precipice) {
            self.falling_balls.push(falling_ball);
            self.fallen2 = true;
        }
        if self.fallen {
            return;
        }
        if let Some(falling_ball) = circle_hole_collision(&mut self.balla, &self.hole) {
            self.falling_balls.push(falling_ball);
            self.fallen = true;
        }
    }
}

pub struct Game {
    balls: Vec<Ball>,
    rect_walls: Vec<RectWall>,
    circle_walls: Vec<CircleWall>,
    circle_holes: Vec<CircleHole>,
    rect_holes: Vec<RectHole>,
    falling_balls: Vec<FallingBall>,

    time: f32,
    pub best_time: Option<f32>,
}

impl Game {
    pub fn new(w: f32, h: f32, best_time: Option<f32>) -> Self {
        let spawn_point = Vec2::new(w / 2.0, h / 2.0);
        let ball_count = rand::gen_range(30, 40);
        let ball_radius = 25.0;
        let border_thickness = 90.0;

        let mut balls = Vec::new();
        for _ in 0..ball_count {
            balls.push(Ball::new(
                spawn_point,
                Vec2::ZERO,
                rand::gen_range(ball_radius * 0.8, ball_radius * 1.2),
            ));
        }

        let mut rect_walls = vec![
            RectWall::new(Rect::new(0.0, 0.0, border_thickness, h)),
            RectWall::new(Rect::new(w - border_thickness, 0.0, border_thickness, h)),
        ];
        for _ in 0..rand::gen_range(0, 3) {
            rect_walls.push(RectWall::new(Rect::new(
                w * rand::gen_range(0.1, 0.9),
                h * rand::gen_range(0.1, 0.9),
                50.0 * rand::gen_range(0.2, 4.2),
                50.0 * rand::gen_range(0.2, 4.2),
            )));
        }

        let mut circle_walls = Vec::new();
        for _ in 0..rand::gen_range(0, 3) {
            circle_walls.push(CircleWall::new(
                Vec2::new(w * rand::gen_range(0.1, 0.9), h * rand::gen_range(0.1, 0.9)),
                50.0 * rand::gen_range(0.8, 2.2),
            ));
        }

        let mut circle_holes = Vec::new();
        for _ in 0..rand::gen_range(1, 5) {
            circle_holes.push(CircleHole::new(
                Vec2::new(w * rand::gen_range(0.1, 0.9), h * rand::gen_range(0.1, 0.9)),
                50.0 * rand::gen_range(0.8, 1.2),
            ));
        }

        let rect_holes = vec![
            RectHole::new(Rect::new(0.0, 0.0, w, border_thickness)),
            RectHole::new(Rect::new(0.0, h - border_thickness, w, border_thickness)),
        ];

        for _ in 0..100 {
            let len = balls.len();
            for i in 0..len {
                for j in i + 1..len {
                    let (left, right) = balls.split_at_mut(j);
                    balls_collision(&mut left[i], &mut right[0]);
                }
            }
        }

        Self {
            balls,
            rect_walls,
            circle_walls,
            circle_holes,
            rect_holes,
            falling_balls: Vec::with_capacity(ball_count),
            time: 0.0,
            best_time,
        }
    }

    fn update(&mut self, dt: f32) {
        for ball in &mut self.balls {
            ball.move_ball(dt);
        }

        for falling_ball in &mut self.falling_balls {
            falling_ball.move_ball(dt);
        }

        let len = self.balls.len();
        for i in 0..len {
            for j in i + 1..len {
                let (left, right) = self.balls.split_at_mut(j);
                balls_collision(&mut left[i], &mut right[0]);
            }
        }

        for ball in &mut self.balls {
            for wall in &self.rect_walls {
                rect_wall_collision(ball, wall);
            }
            for wall in &self.circle_walls {
                circle_wall_collision(ball, wall);
            }
        }

        for i in (0..self.balls.len()).rev() {
            let mut fell = false;

            for hole in &self.circle_holes {
                if let Some(falling) = circle_hole_collision(&mut self.balls[i], hole) {
                    self.falling_balls.push(falling);
                    fell = true;
                    break;
                }
            }

            for hole in &self.rect_holes {
                if let Some(falling) = rect_hole_collision(&mut self.balls[i], hole) {
                    self.falling_balls.push(falling);
                    fell = true;
                    break;
                }
            }

            if fell {
                self.balls.remove(i);
            }
        }

        self.falling_balls.retain(|f| f.alpha > 0.0);
    }

    fn draw(&self) {
        for hole in &self.circle_holes {
            hole.draw();
        }
        for hole in &self.rect_holes {
            hole.draw();
        }
        for ball in &self.falling_balls {
            ball.draw();
        }
        for ball in &self.balls {
            ball.draw();
        }
        for wall in &self.rect_walls {
            wall.draw();
        }
        for wall in &self.circle_walls {
            wall.draw();
        }
        draw_text(&format!("Time: {:.2}", self.time), 100., 60., 80., WHITE);
        if let Some(best) = self.best_time {
            draw_text(&format!("Best time: {:.2}", best), 750., 60., 80., WHITE);
        }
    }

    fn push_ball(&mut self) {
        if self.balls.is_empty() {
            return;
        }

        let vel = random_vector() * 400.;
        self.balls[0].velocity = vel;
    }

    pub fn reset(&mut self) -> bool {
        if self.balls.is_empty() {
            if let Some(best) = self.best_time {
                if best > self.time {
                    self.best_time = Some(self.time);
                }
            } else {
                self.best_time = Some(self.time);
            }
            return true;
        }
        false
    }

    pub fn frame_update(&mut self, dt: f32) {
        self.update(dt);
        self.draw();
        self.time += dt;
        if is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::W)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Up)
        {
            self.push_ball();
        }
    }
}
