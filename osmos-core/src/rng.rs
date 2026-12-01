use std::f32::consts::TAU;

/// 确定性随机数生成器。算法是 SplitMix64。
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 返回 `[0, 1)` 的浮点数。
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// 返回 `[low, high)` 的浮点数。
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next_f32()
    }

    /// 返回 `[0, n)` 的整数下标。`n` 必须大于 0。
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }

    /// 返回标准正态分布样本。算法是 Box-Muller。
    pub fn gauss(&mut self) -> f32 {
        let u1 = self.next_f32().max(1e-7);
        let u2 = self.next_f32();
        (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.next_f32() < probability
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..100 {
            assert_eq!(a.next_f32(), b.next_f32());
        }
    }

    #[test]
    fn values_stay_in_range() {
        let mut rng = Rng::new(11);
        for _ in 0..1000 {
            let value = rng.next_f32();
            assert!((0.0..1.0).contains(&value));
            let ranged = rng.range(-3.0, 5.0);
            assert!((-3.0..5.0).contains(&ranged));
            assert!(rng.below(7) < 7);
        }
    }

    #[test]
    fn gaussian_is_centered() {
        let mut rng = Rng::new(3);
        let mut sum = 0.0;
        let samples = 20_000;
        for _ in 0..samples {
            sum += rng.gauss();
        }
        let mean = sum / samples as f32;
        assert!(mean.abs() < 0.05, "mean was {mean}");
    }
}
