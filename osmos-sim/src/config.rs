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
    /// 全场均匀光照。热点模式下为 0。
    pub production: f32,
    /// 漂移热点数量。
    pub sources: usize,
    /// 热点半径。
    pub source_radius: f32,
    /// 热点内每个单元每步获得的能量。
    pub source_rate: f32,
    /// 热点漂移速度。
    pub source_speed: f32,
    /// 场能量每步衰减系数。
    pub decay: f32,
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
    /// 每步最大转向弧度。
    pub max_turn: f32,
    /// 接触吸取速率。
    pub contact_drain: f32,
    /// 触发捕食的能量比。
    pub contact_ratio: f32,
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
            particles: 800,
            max_particles: 1200,
            field_side: 160,
            production: 0.00006,
            sources: 10,
            source_radius: 0.12,
            source_rate: 0.0018,
            source_speed: 0.00025,
            decay: 0.9995,
            field_cap: 1.0,
            diffusion: 0.08,
            uptake: 0.02,
            base_cost: 0.002,
            move_cost: 0.0025,
            birth_cost: 0.05,
            max_age: 6000,
            max_speed: 0.0015,
            force: 0.00012,
            max_turn: 0.07,
            contact_drain: 0.003,
            contact_ratio: 1.2,
            sensor_range: 0.05,
            reproduce_age: 120,
            initial_energy: 1.4,
            initial_field: 0.05,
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
        assert!(self.sources > 0);
        assert!(self.source_radius.is_finite() && self.source_radius > 0.0);
        assert!(self.source_rate.is_finite() && self.source_rate > 0.0);
        assert!(self.source_speed.is_finite() && self.source_speed >= 0.0);
        assert!(self.decay.is_finite() && (0.0..=1.0).contains(&self.decay));
        assert!(self.max_turn.is_finite() && self.max_turn > 0.0);
        assert!(self.contact_drain.is_finite() && self.contact_drain > 0.0);
        assert!(self.contact_ratio.is_finite() && self.contact_ratio > 1.0);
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
