use crate::rng::Rng;

/// 感知输入数量。
pub const INPUTS: usize = 22;
/// 循环层单元数量。
pub const HIDDEN: usize = 12;
/// 动作输出数量。
pub const OUTPUTS: usize = 6;
/// 全部权重数量。
pub const PARAMS: usize = INPUTS * HIDDEN + HIDDEN * HIDDEN + HIDDEN + OUTPUTS * HIDDEN + OUTPUTS;

const WEIGHT_RANGE: f32 = 6.0;

/// 单个质体的基因组：一个小型循环网络，加上若干可变异性状。
#[derive(Clone, Debug)]
pub struct Genome {
    weights: [f32; PARAMS],
    /// 色相，范围 `[0, 1)`。
    pub hue: f32,
    /// 视觉半径，世界单位。
    pub size: f32,
    /// 基础代谢倍率。
    pub metabolism: f32,
    /// 子代权重噪声标准差。
    pub mutation: f32,
    /// 分裂所需能量。
    pub split: f32,
    /// 推力倍率。
    pub thrust: f32,
    /// 转向对猎物方位的响应，正数表示追击。
    pub steer_prey: f32,
    /// 转向对威胁方位的响应，负数表示逃离。
    pub steer_threat: f32,
}

impl Genome {
    /// 生成随机基因组。权重使用缩放正态分布。
    pub fn random(rng: &mut Rng) -> Self {
        let mut weights = [0.0; PARAMS];
        let input_end = INPUTS * HIDDEN;
        let hidden_end = input_end + HIDDEN * HIDDEN;
        let bias_end = hidden_end + HIDDEN;
        let out_end = bias_end + OUTPUTS * HIDDEN;
        let input_scale = 0.9 / (INPUTS as f32).sqrt();
        let hidden_scale = 0.9 / (HIDDEN as f32).sqrt();

        for weight in &mut weights[..input_end] {
            *weight = rng.gauss() * input_scale;
        }
        for weight in &mut weights[input_end..hidden_end] {
            *weight = rng.gauss() * hidden_scale;
        }
        for weight in &mut weights[hidden_end..bias_end] {
            *weight = rng.gauss() * 0.1;
        }
        for weight in &mut weights[bias_end..out_end] {
            *weight = rng.gauss() * hidden_scale;
        }
        for weight in &mut weights[out_end..] {
            *weight = rng.gauss() * 0.1;
        }
        Self {
            weights,
            hue: rng.next_f32(),
            size: rng.range(0.0035, 0.0085),
            metabolism: rng.range(0.7, 1.4),
            mutation: rng.range(0.03, 0.12),
            split: rng.range(1.2, 2.6),
            thrust: rng.range(0.6, 1.5),
            steer_prey: rng.range(-1.6, 1.6),
            steer_threat: rng.range(-1.6, 1.6),
        }
    }

    /// 变异出一份新基因组，用于子代。亲本保持不变。
    pub fn mutated(&self, rng: &mut Rng) -> Self {
        let mut child = self.clone();
        child.mutate(rng);
        child
    }

    fn mutate(&mut self, rng: &mut Rng) {
        let sigma = self.mutation;
        for weight in &mut self.weights {
            let roll = rng.next_f32();
            if roll < 0.90 {
                *weight += rng.gauss() * sigma;
            } else if roll < 0.995 {
                *weight += rng.gauss() * sigma * 6.0;
            } else {
                *weight = rng.gauss() * 0.5;
            }
            *weight = weight.clamp(-WEIGHT_RANGE, WEIGHT_RANGE);
        }

        self.hue = (self.hue + rng.gauss() * 0.015).rem_euclid(1.0);
        self.size = clamp(self.size + rng.gauss() * 0.0003, 0.003, 0.009);
        self.metabolism = clamp(self.metabolism + rng.gauss() * 0.02, 0.55, 1.7);
        self.mutation = clamp(self.mutation + rng.gauss() * 0.004, 0.01, 0.22);
        self.split = clamp(self.split + rng.gauss() * 0.03, 0.9, 3.2);
        self.thrust = clamp(self.thrust + rng.gauss() * 0.03, 0.4, 1.9);
        self.steer_prey = clamp(self.steer_prey + rng.gauss() * 0.05, -2.0, 2.0);
        self.steer_threat = clamp(self.steer_threat + rng.gauss() * 0.05, -2.0, 2.0);
    }

    /// 计算一次前向传播，并更新循环状态。
    pub fn think(&self, inputs: &[f32; INPUTS], state: &mut [f32; HIDDEN]) -> [f32; OUTPUTS] {
        let w_in = &self.weights[..INPUTS * HIDDEN];
        let w_rec = &self.weights[INPUTS * HIDDEN..INPUTS * HIDDEN + HIDDEN * HIDDEN];
        let b_hidden = &self.weights
            [INPUTS * HIDDEN + HIDDEN * HIDDEN..INPUTS * HIDDEN + HIDDEN * HIDDEN + HIDDEN];
        let w_out = &self.weights[INPUTS * HIDDEN + HIDDEN * HIDDEN + HIDDEN..PARAMS - OUTPUTS];
        let b_out = &self.weights[PARAMS - OUTPUTS..];

        let mut next = [0.0; HIDDEN];
        for unit in 0..HIDDEN {
            let mut sum = b_hidden[unit];
            let row = &w_in[unit * INPUTS..unit * INPUTS + INPUTS];
            for index in 0..INPUTS {
                sum += row[index] * inputs[index];
            }
            let rec = &w_rec[unit * HIDDEN..unit * HIDDEN + HIDDEN];
            for index in 0..HIDDEN {
                sum += rec[index] * state[index];
            }
            next[unit] = sum.tanh();
        }
        *state = next;

        let mut outputs = [0.0; OUTPUTS];
        for unit in 0..OUTPUTS {
            let row = &w_out[unit * HIDDEN..unit * HIDDEN + HIDDEN];
            let mut sum = b_out[unit];
            for index in 0..HIDDEN {
                sum += row[index] * state[index];
            }
            outputs[unit] = sum.tanh();
        }
        outputs
    }

    pub fn weights(&self) -> &[f32; PARAMS] {
        &self.weights
    }
}

fn clamp(value: f32, low: f32, high: f32) -> f32 {
    value.max(low).min(high)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_contiguous() {
        assert_eq!(PARAMS, 22 * 12 + 12 * 12 + 12 + 6 * 12 + 6);
    }

    #[test]
    fn same_seed_gives_same_genome() {
        let a = Genome::random(&mut Rng::new(5));
        let b = Genome::random(&mut Rng::new(5));
        assert_eq!(a.weights, b.weights);
        assert_eq!(a.hue, b.hue);
    }

    #[test]
    fn mutation_changes_child_not_parent() {
        let mut rng = Rng::new(9);
        let parent = Genome::random(&mut rng);
        let child = parent.mutated(&mut rng);
        assert_ne!(parent.weights, child.weights);
        assert!(child.size >= 0.003 && child.size <= 0.009);
        assert!(child.mutation >= 0.01 && child.mutation <= 0.22);
        assert!((0.0..1.0).contains(&child.hue));
    }

    #[test]
    fn network_output_is_bounded() {
        let mut rng = Rng::new(2);
        let genome = Genome::random(&mut rng);
        let mut state = [0.0; HIDDEN];
        let inputs = [0.5; INPUTS];
        for _ in 0..10 {
            let outputs = genome.think(&inputs, &mut state);
            for value in outputs {
                assert!(value.is_finite() && (-1.0..=1.0).contains(&value));
            }
        }
    }
}
