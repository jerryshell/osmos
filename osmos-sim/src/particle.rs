use osmos_core::{Vec2, HIDDEN};

/// 每个质体最多同时持有的结合数量。
pub const MAX_BONDS: usize = 3;

/// 一个质体：位置、能量、基因组、循环网络状态和结合关系。
#[derive(Clone, Debug)]
pub struct Particle {
    pub id: u32,
    pub position: Vec2,
    pub velocity: Vec2,
    pub energy: f32,
    pub age: u32,
    /// 基因组在存储中的下标。
    pub genome: u32,
    pub state: [f32; HIDDEN],
    pub thrust: Vec2,
    pub gate: f32,
    /// 已结合的邻居下标。
    pub bonds: [u32; MAX_BONDS],
    pub bond_count: u8,
    /// 当前朝向，弧度。
    pub heading: f32,
    /// 视觉半径的基础值，来自基因组。
    pub size: f32,
    /// 攻击意图，来自网络输出，接触时生效。
    pub aggression: f32,
    /// 被吸取后的高亮计时。
    pub flash: u8,
    /// 动作冷却，避免每步重复结合或攻击。
    pub cooldown: u8,
    pub alive: bool,
}

impl Particle {
    /// 半径随能量增长，捕食者在画面上明显更大。
    pub fn radius(&self) -> f32 {
        self.size * (0.7 + 0.45 * self.energy.max(0.0).sqrt())
    }
}
