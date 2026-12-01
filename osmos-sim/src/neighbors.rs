use osmos_core::Vec2;

/// 邻域网格分辨率。单元边长覆盖最大的互动半径。
pub const NEIGHBOR_SIDE: usize = 32;

/// 质体下标的均匀网格。每步重建，只在结合和攻击时查询。
#[derive(Clone, Debug)]
pub struct Neighbors {
    cells: Vec<Vec<u32>>,
}

impl Default for Neighbors {
    fn default() -> Self {
        Self::new()
    }
}

impl Neighbors {
    pub fn new() -> Self {
        Self {
            cells: (0..NEIGHBOR_SIDE * NEIGHBOR_SIDE)
                .map(|_| Vec::new())
                .collect(),
        }
    }

    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            cell.clear();
        }
    }

    pub fn insert(&mut self, index: usize, position: Vec2) {
        let cell = cell_index(position);
        self.cells[cell].push(index as u32);
    }

    /// 把 3 × 3 邻域的下标写入 `out`。
    pub fn query(&self, position: Vec2, out: &mut Vec<u32>) {
        out.clear();
        let side = NEIGHBOR_SIDE as isize;
        let base_x = (position.x * NEIGHBOR_SIDE as f32).floor() as isize;
        let base_y = (position.y * NEIGHBOR_SIDE as f32).floor() as isize;
        for dy in -1..=1 {
            let y = (base_y + dy).rem_euclid(side) as usize;
            for dx in -1..=1 {
                let x = (base_x + dx).rem_euclid(side) as usize;
                out.extend_from_slice(&self.cells[y * NEIGHBOR_SIDE + x]);
            }
        }
    }
}

fn cell_index(position: Vec2) -> usize {
    let side = NEIGHBOR_SIDE as isize;
    let x = (position.x * NEIGHBOR_SIDE as f32).floor() as isize;
    let y = (position.y * NEIGHBOR_SIDE as f32).floor() as isize;
    y.rem_euclid(side) as usize * NEIGHBOR_SIDE + x.rem_euclid(side) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_covers_the_seam() {
        let mut grid = Neighbors::new();
        grid.insert(0, Vec2::new(0.99, 0.99));
        let mut out = Vec::new();
        grid.query(Vec2::new(0.01, 0.01), &mut out);
        assert!(out.contains(&0));
    }
}
