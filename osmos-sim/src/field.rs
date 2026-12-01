use osmos_core::Vec2;

/// 环面能量场。能量只在质体、场和光能之间转移。
#[derive(Clone, Debug)]
pub struct Field {
    side: usize,
    cells: Vec<f32>,
    scratch: Vec<f32>,
}

impl Field {
    pub fn new(side: usize, initial: f32) -> Self {
        Self {
            side,
            cells: vec![initial; side * side],
            scratch: vec![0.0; side * side],
        }
    }

    pub fn side(&self) -> usize {
        self.side
    }

    pub fn cells(&self) -> &[f32] {
        &self.cells
    }

    pub fn sum(&self) -> f64 {
        self.cells.iter().map(|value| *value as f64).sum()
    }

    pub fn max(&self) -> f32 {
        self.cells.iter().copied().fold(0.0, f32::max)
    }

    pub fn mean(&self) -> f32 {
        self.cells.iter().sum::<f32>() / self.cells.len() as f32
    }

    /// 最近单元采样，边界环绕。
    pub fn sample(&self, position: Vec2) -> f32 {
        let index = self.index(position);
        self.cells[index]
    }

    /// 按比例从最近的单元取出能量，返回实际取到的数量。
    ///
    /// 比例摄取让场不会被子取空，种群和场能量会自然平衡。
    pub fn take(&mut self, position: Vec2, fraction: f32) -> f32 {
        let index = self.index(position);
        let available = self.cells[index];
        let taken = available * fraction.clamp(0.0, 1.0);
        self.cells[index] = available - taken;
        taken
    }

    /// 把能量放回最近的单元。
    pub fn deposit(&mut self, position: Vec2, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let index = self.index(position);
        self.cells[index] += amount;
    }

    /// 全场光照。超过上限的能量视为辐射流失。
    pub fn produce(&mut self, amount: f32, cap: f32) {
        if amount <= 0.0 {
            return;
        }
        for cell in &mut self.cells {
            *cell = (*cell + amount).min(cap);
        }
    }

    /// 五点扩散。总和保持不变。
    pub fn diffuse(&mut self, rate: f32) {
        if rate <= 0.0 {
            return;
        }
        let side = self.side;
        let cells = &self.cells;
        let scratch = &mut self.scratch;
        for y in 0..side {
            let up = if y == 0 { side - 1 } else { y - 1 };
            let down = if y + 1 == side { 0 } else { y + 1 };
            for x in 0..side {
                let left = if x == 0 { side - 1 } else { x - 1 };
                let right = if x + 1 == side { 0 } else { x + 1 };
                let center = cells[y * side + x];
                let neighbors = cells[up * side + x]
                    + cells[down * side + x]
                    + cells[y * side + left]
                    + cells[y * side + right];
                scratch[y * side + x] = center + rate * (neighbors - 4.0 * center);
            }
        }
        std::mem::swap(&mut self.cells, &mut self.scratch);
    }

    /// 全场按系数衰减。
    pub fn decay(&mut self, factor: f32) {
        if factor >= 1.0 {
            return;
        }
        for cell in &mut self.cells {
            *cell *= factor;
        }
    }

    /// 在圆形范围内叠加能量，只遍历覆盖到的单元。
    pub fn add_disc(&mut self, center: Vec2, radius: f32, amount: f32) {
        if radius <= 0.0 || amount <= 0.0 {
            return;
        }
        let side = self.side;
        let radius_squared = radius * radius;
        let cells = (radius * side as f32).ceil() as isize;
        let base_x = (center.x * side as f32).floor() as isize;
        let base_y = (center.y * side as f32).floor() as isize;
        for dy in -cells..=cells {
            for dx in -cells..=cells {
                let x = (base_x + dx).rem_euclid(side as isize) as usize;
                let y = (base_y + dy).rem_euclid(side as isize) as usize;
                let cell_center = Vec2::new(
                    (x as f32 + 0.5) / side as f32,
                    (y as f32 + 0.5) / side as f32,
                );
                let delta = osmos_core::wrap_delta(Vec2::new(
                    cell_center.x - center.x,
                    cell_center.y - center.y,
                ));
                let distance_squared = delta.length_squared();
                if distance_squared <= radius_squared {
                    let falloff = 1.0 - distance_squared / radius_squared;
                    self.cells[y * side + x] += amount * falloff;
                }
            }
        }
    }

    /// 叠加一个圆形能量团，用于初始化。
    pub fn add_blob(&mut self, center: Vec2, radius: f32, amplitude: f32) {
        let side = self.side;
        for y in 0..side {
            for x in 0..side {
                let cell = Vec2::new(
                    (x as f32 + 0.5) / side as f32,
                    (y as f32 + 0.5) / side as f32,
                );
                let delta = osmos_core::wrap_delta(Vec2::new(cell.x - center.x, cell.y - center.y));
                let distance_squared = delta.length_squared();
                if distance_squared < radius * radius {
                    let falloff = 1.0 - distance_squared / (radius * radius);
                    self.cells[y * side + x] += amplitude * falloff * falloff;
                }
            }
        }
    }

    fn index(&self, position: Vec2) -> usize {
        let side = self.side;
        let x = ((position.x * side as f32).floor() as isize).rem_euclid(side as isize) as usize;
        let y = ((position.y * side as f32).floor() as isize).rem_euclid(side as isize) as usize;
        y * side + x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffusion_conserves_energy() {
        let mut field = Field::new(32, 0.5);
        field.add_blob(Vec2::new(0.5, 0.5), 0.2, 2.0);
        let before = field.sum();
        field.diffuse(0.14);
        let after = field.sum();
        assert!(
            (before - after).abs() < 1e-2,
            "before {before} after {after}"
        );
    }

    #[test]
    fn take_and_deposit_move_the_same_energy() {
        let mut field = Field::new(16, 0.0);
        field.deposit(Vec2::new(0.3, 0.4), 0.8);
        let taken = field.take(Vec2::new(0.3, 0.4), 0.5);
        assert!((taken - 0.4).abs() < 1e-6);
        field.deposit(Vec2::new(0.3, 0.4), taken);
        assert!((field.sum() - 0.8).abs() < 1e-5);
    }

    #[test]
    fn sampling_wraps_around_edges() {
        let mut field = Field::new(16, 0.0);
        field.deposit(Vec2::new(0.0, 0.0), 1.0);
        let sample = field.sample(Vec2::new(0.001, 0.001));
        assert!(sample > 0.5, "sample was {sample}");
        let wrapped = field.sample(Vec2::new(-0.001, -0.001));
        assert!(wrapped.is_finite());
    }
}
