use macroquad::prelude::*;
use rayon::prelude::*;
use crate::particle::Particle;
use crate::quad_tree::QuadTreeNode;
use crate::rule_matrix::RuleMatrix;

pub struct Simulation {
    pub particles: Vec<Particle>,
    pub rules: RuleMatrix,
    pub force_factor: f32,
    pub max_radius: f32,
    pub drag: f32,
}

impl Simulation {
    pub fn new(num_colors: usize, num_particles: usize) -> Self {
        let rules = RuleMatrix::new(num_colors);
        let mut particles = Vec::new();

        for _ in 0..num_particles {
            particles.push(Particle {
                pos: vec2(
                    rand::gen_range(0.0, screen_width()),
                    rand::gen_range(0.0, screen_height()),
                ),
                vel: vec2(rand::gen_range(-1.0, 1.0), rand::gen_range(-1.0, 1.0)),
                color_index: rand::gen_range(0, num_colors),
            });
        }

        Simulation {
            particles,
            rules,
            force_factor: 50.0,
            max_radius: 100.0,
            drag: 0.95,
        }
    }

    pub fn update(&mut self, dt: f32) {
        // update positions
        for particle in &mut self.particles {
            particle.pos += particle.vel * dt;
        }

        // build quad tree
        let quad_tree = QuadTreeNode::build(
            Rect::new(0.0, 0.0, screen_width(), screen_height()),
            &self.particles,
        );

        // calculate forces in parallel
        let forces: Vec<Vec2> = (0..self.particles.len())
            .into_par_iter()
            .map(|i| self.calculate_force(i, &quad_tree))
            .collect();

        // apply forces
        let drag_factor = self.drag.powf(dt * 60.0);
        for (i, force) in forces.iter().enumerate() {
            self.particles[i].vel += *force * dt;
            self.particles[i].vel *= drag_factor;
        }
    }

    fn calculate_force(&self, particle_index: usize, quad_tree: &QuadTreeNode) -> Vec2 {
        let this_pos = self.particles[particle_index].pos;
        let this_color = self.particles[particle_index].color_index;
        let mut force_sum = vec2(0.0, 0.0);

        let nearby = quad_tree.get_indices_in_radius(this_pos, self.max_radius);
        for other_index in nearby {
            if other_index == particle_index {
                continue;
            }

            let other = &self.particles[other_index];
            let difference = other.pos - this_pos;
            let distance = difference.length();

            if distance > 0.0 && distance < self.max_radius {
                let rule = self.rules.get(this_color, other.color_index);
                let direction = difference / distance;
                let d = distance / self.max_radius;
                let force_magnitude = force_curve(d, rule);
                force_sum += direction * force_magnitude * self.force_factor;
            }
        }

        force_sum
    }
}

fn force_curve(d: f32, rule: f32) -> f32 {
    const BETA: f32 = 0.3;

    if d < BETA {
        d / BETA - 1.0
    } else {
        let peak = (BETA + 1.0) / 2.0;
        let half_width = (1.0 - BETA) / 2.0;
        let x = (d - peak) / half_width;
        rule * (1.0 - x * x)
    }
}
