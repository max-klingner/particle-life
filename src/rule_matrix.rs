use macroquad::prelude::*;

pub const COLORS: [Color; 12] = [
    RED, BLUE, GREEN, YELLOW, PURPLE, ORANGE,
    PINK, SKYBLUE, LIME, GOLD, VIOLET, BEIGE,
];

pub struct RuleMatrix {
    values: Vec<f32>,
    size: usize,
}

impl RuleMatrix {
    pub fn new(size: usize) -> Self {
        let mut values = Vec::new();
        for _ in 0..(size * size) {
            values.push(rand::gen_range(-1.0, 1.0));
        }
        RuleMatrix { values, size }
    }

    pub fn get(&self, index_a: usize, index_b: usize) -> f32 {
        let index = (index_a * self.size) + index_b;
        self.values[index]
    }

    pub fn draw(&self, x: f32, y: f32, cell_size: f32) {
        let padding = 10.0;
        let left_margin = cell_size / 2.0 + 5.0 + 4.0;
        let top_margin = 14.0;
        let grid_size = self.size as f32 * cell_size;

        draw_rectangle(
            x - left_margin - padding,
            y - top_margin - padding,
            left_margin + grid_size + padding * 2.0,
            top_margin + grid_size + padding * 2.0,
            Color::new(0.1, 0.1, 0.1, 1.0),
        );

        for row in 0..self.size {
            for col in 0..self.size {
                let rule = self.get(row, col);

                let color = if rule > 0.0 {
                    Color::new(0.0, rule, 0.0, 1.0)
                } else {
                    Color::new(-rule, 0.0, 0.0, 1.0)
                };

                let cell_x = x + col as f32 * cell_size;
                let cell_y = y + row as f32 * cell_size;

                draw_rectangle(cell_x, cell_y, cell_size - 1.0, cell_size - 1.0, color);
            }
        }

        for row in 0..self.size {
            let label_y = y + row as f32 * cell_size + cell_size / 2.0 + 3.0;
            draw_circle(x - cell_size / 2.0 - 5.0, label_y - 3.0, 4.0, COLORS[row]);
        }

        for col in 0..self.size {
            let label_x = x + col as f32 * cell_size + cell_size / 2.0;
            draw_circle(label_x, y - 10.0, 4.0, COLORS[col]);
        }
    }
}
