/// 一帧的统计量。
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub tick: u64,
    pub population: usize,
    pub births: u64,
    pub deaths: u64,
    pub field_energy: f64,
    pub particle_energy: f64,
    pub mean_energy: f32,
    pub mean_age: f32,
    pub max_age: u32,
    pub bonds: usize,
    pub kills: u64,
    pub bites: u64,
    pub mean_turn: f32,
    pub chase_rate: f32,
    pub flee_rate: f32,
    pub dissipated: f64,
}

/// 扁平快照。供 WebAssembly 和命令行复用。
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub tick: u64,
    pub field_side: usize,
    pub field: Vec<u8>,
    pub ids: Vec<u32>,
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub energy: Vec<f32>,
    pub size: Vec<f32>,
    pub hue: Vec<f32>,
    pub age: Vec<f32>,
    pub flash: Vec<u8>,
    pub bond_a: Vec<u32>,
    pub bond_b: Vec<u32>,
    /// 吸取事件：x1, y1, x2, y2, 剩余寿命。
    pub feeds: Vec<f32>,
    pub stats: Stats,
}

impl Snapshot {
    pub fn new(field_side: usize) -> Self {
        Self {
            field_side,
            field: vec![0; field_side * field_side],
            ..Self::default()
        }
    }

    pub fn clear(&mut self, field_side: usize) {
        self.field_side = field_side;
        self.field.resize(field_side * field_side, 0);
        self.ids.clear();
        self.xs.clear();
        self.ys.clear();
        self.vx.clear();
        self.vy.clear();
        self.energy.clear();
        self.size.clear();
        self.hue.clear();
        self.age.clear();
        self.flash.clear();
        self.bond_a.clear();
        self.bond_b.clear();
        self.feeds.clear();
    }

    pub fn population(&self) -> usize {
        self.ids.len()
    }
}
