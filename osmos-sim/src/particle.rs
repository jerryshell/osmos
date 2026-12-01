use osmos_core::{Vec2, HIDDEN};

/// 一个质体：位置、能量、基因组和一个循环网络状态。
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
    pub alive: bool,
}
