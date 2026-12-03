// src/voronoi_water.rs

extern crate alloc;

use alloc::vec::Vec;

use uefi::proto::console::gop::BltPixel;

#[derive(Clone, Copy)]
struct Seed {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
}

pub struct VoronoiWater {
    width: usize,
    height: usize,
    seeds: [Seed; 24],
    backbuffer: Vec<BltPixel>,
}

impl VoronoiWater {
    pub fn new(width: usize, height: usize) -> Self {
        let mut seeds = [Seed { x: 0, y: 0, vx: 0, vy: 0 }; 24];
        let mut rng: u32 = 0x1337_CAFE;
        for s in seeds.iter_mut() {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            s.x = (rng % width as u32) as i32;
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            s.y = (rng % height as u32) as i32;
            s.vx = ((rng >> 8) % 5) as i32 - 2;
            s.vy = ((rng >> 16) % 5) as i32 - 2;
            if s.vx == 0 {
                s.vx = 1;
            }
            if s.vy == 0 {
                s.vy = -1;
            }
        }
        Self {
            width,
            height,
            seeds,
            backbuffer: alloc::vec![BltPixel::new(0, 0, 0); width * height],
        }
    }

    pub fn update_and_render(&mut self, tick: i32) -> &[BltPixel] {
        // 1. Move seed points and bounce off screen edges
        for s in self.seeds.iter_mut() {
            s.x += s.vx;
            s.y += s.vy;
            if s.x <= 0 || s.x >= self.width as i32 {
                s.vx = -s.vx;
            }
            if s.y <= 0 || s.y >= self.height as i32 {
                s.vy = -s.vy;
            }
        }

        // 2. Render in 2x2 blocks for 4x speed boost on high-res GOP modes
        for y in (0..self.height).step_by(2) {
            for x in (0..self.width).step_by(2) {
                let px = x as i32;
                let py = y as i32;
                let mut d1 = i32::MAX;
                let mut d2 = i32::MAX;
                let mut nearest_dx = 0;
                let mut nearest_dy = 0;

                // Find closest (d1) and second-closest (d2) seed squared
                for s in self.seeds.iter() {
                    let dx = px - s.x;
                    let dy = py - s.y;
                    let dist_sq = dx * dx + dy * dy;

                    if dist_sq < d1 {
                        d2 = d1;
                        d1 = dist_sq;
                        nearest_dx = dx;
                        nearest_dy = dy;
                    } else if dist_sq < d2 {
                        d2 = dist_sq;
                    }
                }

                // 3. Displace coordinates using the vector from the nearest cell
                let disp_x = px + (nearest_dx >> 2);
                let disp_y = py + (nearest_dy >> 2);

                // Procedural background wave pattern warped by Voronoi displacement
                let wave = ((disp_x + tick) ^ (disp_y - tick)) & 0x3F;

                // Edge highlight (caustic ridge) where d1 and d2 are close
                let edge = (d2 - d1).clamp(0, 4096) >> 5;
                let foam = if edge < 18 { (18 - edge) * 10 } else { 0 };

                let r = (10 + (foam >> 1)).min(255) as u8;
                let g = (65 + wave + foam).min(255) as u8;
                let b = (140 + wave + foam).min(255) as u8;
                let pixel = BltPixel::new(r, g, b);

                // Write 2x2 block
                let row0 = y * self.width + x;
                self.backbuffer[row0] = pixel;
                if x + 1 < self.width {
                    self.backbuffer[row0 + 1] = pixel;
                }
                if y + 1 < self.height {
                    let row1 = (y + 1) * self.width + x;
                    self.backbuffer[row1] = pixel;
                    if x + 1 < self.width {
                        self.backbuffer[row1 + 1] = pixel;
                    }
                }
            }
        }

        &self.backbuffer
    }
}
