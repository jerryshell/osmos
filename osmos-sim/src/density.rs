use osmos_core::Vec2;

/// 密度网格的分辨率。
pub const DENSITY_SIDE: usize = 32;
const DENSITY_SCALE: f32 = 16.0;

/// 质体数量的粗网格。每步重建，用于局部拥挤感知。
#[derive(Clone, Debug)]
pub struct DensityGrid {
    counts: Vec<u16>,
}

impl Default for DensityGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl DensityGrid {
    pub fn new() -> Self {
        Self {
            counts: vec![0; DENSITY_SIDE * DENSITY_SIDE],
        }
    }

    pub fn clear(&mut self) {
        self.counts.fill(0);
    }

    pub fn add(&mut self, position: Vec2) {
        let index = index(position);
        self.counts[index] = self.counts[index].saturating_add(1);
    }

    /// 返回归一化密度，范围 `[0, 1]`。
    pub fn at(&self, position: Vec2) -> f32 {
        (self.counts[index(position)] as f32 / DENSITY_SCALE).min(1.0)
    }

    /// 返回相对当前位置的归一化密度。
    pub fn offset(&self, position: Vec2, dx: f32, dy: f32) -> f32 {
        self.at(Vec2::new(position.x + dx, position.y + dy))
    }
}

fn index(position: Vec2) -> usize {
    let side = DENSITY_SIDE as isize;
    let x = ((position.x * DENSITY_SIDE as f32).floor() as isize).rem_euclid(side) as usize;
    let y = ((position.y * DENSITY_SIDE as f32).floor() as isize).rem_euclid(side) as usize;
    y * DENSITY_SIDE + x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_wrap_around_edges() {
        let mut grid = DensityGrid::new();
        grid.add(Vec2::new(0.999, 0.999));
        assert!(grid.at(Vec2::new(-0.001, -0.001)) > 0.0);
    }
}
