/// 仿真步进频率。
pub const TICKS_PER_SECOND: u32 = 60;

/// 仿真参数。
#[derive(Clone, Copy, Debug)]
pub struct SimConfig {
    pub seed: u64,
    /// 初始质体数量。
    pub particles: usize,
    /// 质体数量上限。
    pub max_particles: usize,
    /// 能量场分辨率，边长。
    pub field_side: usize,
    /// 每个场单元每步获得的光能。
    pub production: f32,
    /// 场单元能量上限。
    pub field_cap: f32,
    /// 扩散系数，范围 `[0, 0.25)`。
    pub diffusion: f32,
    /// 每步最多吸收的场能量。
    pub uptake: f32,
    /// 基础代谢，每步消耗。
    pub base_cost: f32,
    /// 推力代谢系数。
    pub move_cost: f32,
    /// 分裂时归还能量场的固定成本。
    pub birth_cost: f32,
    /// 最长寿命，单位步。
    pub max_age: u32,
    /// 速度上限，世界单位每步。
    pub max_speed: f32,
    /// 推力加速度。
    pub force: f32,
    /// 感知半径。
    pub sensor_range: f32,
    /// 允许分裂的最小年龄。
    pub reproduce_age: u32,
    /// 初始能量。
    pub initial_energy: f32,
    /// 初始场能量均值。
    pub initial_field: f32,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            seed: 0x0D15_EA5E,
            particles: 500,
            max_particles: 1400,
            field_side: 160,
            production: 0.0003,
            field_cap: 1.0,
            diffusion: 0.14,
            uptake: 0.03,
            base_cost: 0.0035,
            move_cost: 0.0025,
            birth_cost: 0.05,
            max_age: 6000,
            max_speed: 0.0015,
            force: 0.00012,
            sensor_range: 0.05,
            reproduce_age: 120,
            initial_energy: 0.9,
            initial_field: 0.45,
        }
    }
}

impl SimConfig {
    pub fn validate(&self) {
        assert!(self.particles > 0, "at least one particle is required");
        assert!(
            self.max_particles >= self.particles,
            "capacity must cover the initial population"
        );
        assert!(self.field_side >= 16, "field is too small");
        assert!(self.production.is_finite() && self.production >= 0.0);
        assert!(self.field_cap.is_finite() && self.field_cap > 0.0);
        assert!((0.0..0.25).contains(&self.diffusion));
        assert!(self.uptake.is_finite() && self.uptake > 0.0);
        assert!(self.base_cost.is_finite() && self.base_cost > 0.0);
        assert!(self.move_cost.is_finite() && self.move_cost >= 0.0);
        assert!(self.birth_cost.is_finite() && self.birth_cost >= 0.0);
        assert!(self.max_age > 0);
        assert!(self.max_speed.is_finite() && self.max_speed > 0.0);
        assert!(self.force.is_finite() && self.force > 0.0);
        assert!(self.sensor_range.is_finite() && self.sensor_range > 0.0);
        assert!(self.reproduce_age > 0);
        assert!(self.initial_energy.is_finite() && self.initial_energy > 0.0);
        assert!(self.initial_field.is_finite() && self.initial_field >= 0.0);
    }
}
