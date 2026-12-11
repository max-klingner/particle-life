use macroquad::prelude::*;
use crate::particle::Particle;

pub struct QuadTreeNode {
    pub rect: Rect,
    pub particle_indices: Vec<usize>,
    pub children: Vec<QuadTreeNode>,
}

impl QuadTreeNode {
    fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    fn subdivide(&mut self) {
        let half_w = self.rect.w / 2.0;
        let half_h = self.rect.h / 2.0;
        let x = self.rect.x;
        let y = self.rect.y;

        let offsets = [(0.0, 0.0), (half_w, 0.0), (0.0, half_h), (half_w, half_h)];

        for (dx, dy) in offsets {
            self.children.push(QuadTreeNode {
                rect: Rect::new(x + dx, y + dy, half_w, half_h),
                particle_indices: Vec::new(),
                children: Vec::new(),
            });
        }
    }

    fn overflow(&mut self, particles: &[Particle]) {
        if self.particle_indices.len() > 20 {
            self.subdivide();

            // switches owner and leaves indicies with empty Vec::new()
            let indices = std::mem::take(&mut self.particle_indices);
            for index in indices {
                let pos = particles[index].pos;
                self.add_particle(index, pos, particles);
            }
        }
    }

    fn add_particle(&mut self, index: usize, pos: Vec2, particles: &[Particle]) -> bool {
        if self.is_leaf() {
            if self.rect.contains(pos) {
                self.particle_indices.push(index);
                self.overflow(particles);
                true
            } else {
                false
            }
        } else {
            for child in &mut self.children {
                if child.add_particle(index, pos, particles) {
                    return true;
                }
            }
            false
        }
    }

    pub fn build(bounds: Rect, particles: &[Particle]) -> Self {
        let mut root = QuadTreeNode {
            rect: bounds,
            particle_indices: Vec::new(),
            children: Vec::new(),
        };

        for (i, particle) in particles.iter().enumerate() {
            root.add_particle(i, particle.pos, particles);
        }

        root
    }

    pub fn get_indices_in_radius(&self, center: Vec2, radius: f32) -> Vec<usize> {
        let mut result = Vec::new();
        self.collect_in_radius(center, radius, &mut result);
        result
    }

    fn collect_in_radius(&self, center: Vec2, radius: f32, result: &mut Vec<usize>) {
        fn rect_overlaps_circle(rect: Rect, center: Vec2, radius: f32) -> bool {
            let closest_x = center.x.clamp(rect.x, rect.x + rect.w);
            let closest_y = center.y.clamp(rect.y, rect.y + rect.h);
            let dx = center.x - closest_x;
            let dy = center.y - closest_y;
            (dx * dx + dy * dy) <= (radius * radius)
        }

        if !rect_overlaps_circle(self.rect, center, radius) {
            return;
        }

        if self.is_leaf() {
            result.extend(&self.particle_indices);
        } else {
            for child in &self.children {
                child.collect_in_radius(center, radius, result);
            }
        }
    }
}
