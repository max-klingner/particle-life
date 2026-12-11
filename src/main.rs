mod quad_tree;
mod particle;
mod rule_matrix;
mod simulation;

use macroquad::prelude::*;
use rule_matrix::COLORS;
use simulation::Simulation;

fn window_conf() -> Conf {
    Conf {
        window_title: "Particle Life".to_owned(),
        window_width: 1920,
        window_height: 1080,
        fullscreen: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut sim = Simulation::new(7, 5000);

    loop {
        let dt = get_frame_time();

        sim.update(dt);

        clear_background(BLACK);

        for particle in &sim.particles {
            draw_circle(
                particle.pos.x,
                particle.pos.y,
                3.0,
                COLORS[particle.color_index],
            );
        }

        sim.rules.draw(30.0, 30.0, 22.0);

        let fps_text = format!("FPS: {}", get_fps());
        let dims = measure_text(&fps_text, None, 30, 1.0);
        draw_text(&fps_text, screen_width() - dims.width - 10.0, 30.0, 30.0, GREEN);

        next_frame().await;
    }
}
