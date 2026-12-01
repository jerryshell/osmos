use js_sys::Object;
use osmos_sim::{SimConfig, Snapshot, World};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Engine {
    world: World,
    snapshot: Snapshot,
}

#[wasm_bindgen]
impl Engine {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32) -> Self {
        let config = SimConfig {
            seed: seed as u64,
            ..SimConfig::default()
        };
        let world = World::new(config);
        let snapshot = Snapshot::new(world.field_side());
        Self { world, snapshot }
    }

    pub fn step(&mut self, steps: u32) {
        self.world.step_n(steps);
    }

    pub fn reset(&mut self, seed: u32) {
        self.world.reset(seed as u64);
    }

    pub fn population(&self) -> usize {
        self.world.population()
    }

    pub fn capacity(&self) -> usize {
        self.world.capacity()
    }

    pub fn field_side(&self) -> usize {
        self.world.field_side()
    }

    /// 把存活质体写入调用方提供的数组，返回数量。
    #[allow(clippy::too_many_arguments)]
    pub fn copy_particles(
        &mut self,
        ids: &mut [u32],
        xs: &mut [f32],
        ys: &mut [f32],
        energy: &mut [f32],
        size: &mut [f32],
        hues: &mut [f32],
        ages: &mut [f32],
    ) -> usize {
        self.world.snapshot_into(&mut self.snapshot);
        let snapshot = &self.snapshot;
        let count = snapshot
            .population()
            .min(ids.len())
            .min(xs.len())
            .min(ys.len())
            .min(energy.len())
            .min(size.len())
            .min(hues.len())
            .min(ages.len());
        ids[..count].copy_from_slice(&snapshot.ids[..count]);
        xs[..count].copy_from_slice(&snapshot.xs[..count]);
        ys[..count].copy_from_slice(&snapshot.ys[..count]);
        energy[..count].copy_from_slice(&snapshot.energy[..count]);
        size[..count].copy_from_slice(&snapshot.size[..count]);
        hues[..count].copy_from_slice(&snapshot.hue[..count]);
        ages[..count].copy_from_slice(&snapshot.age[..count]);
        count
    }

    /// 把高亮计时写入调用方提供的数组，返回数量。必须在 `copy_particles` 之后调用。
    pub fn copy_flash(&mut self, out: &mut [u8]) -> usize {
        if self.snapshot.tick != self.world.tick() {
            self.world.snapshot_into(&mut self.snapshot);
        }
        let count = self.snapshot.flash.len().min(out.len());
        out[..count].copy_from_slice(&self.snapshot.flash[..count]);
        count
    }

    /// 把吸取事件写入调用方提供的数组，返回浮点数个数。
    pub fn copy_feeds(&mut self, out: &mut [f32]) -> usize {
        if self.snapshot.tick != self.world.tick() {
            self.world.snapshot_into(&mut self.snapshot);
        }
        let count = self.snapshot.feeds.len().min(out.len());
        out[..count].copy_from_slice(&self.snapshot.feeds[..count]);
        count
    }

    /// 把结合关系写入调用方提供的数组，返回数量。必须在 `copy_particles` 之后调用。
    pub fn copy_bonds(&mut self, a: &mut [u32], b: &mut [u32]) -> usize {
        if self.snapshot.tick != self.world.tick() {
            self.world.snapshot_into(&mut self.snapshot);
        }
        let count = self
            .snapshot
            .bond_a
            .len()
            .min(self.snapshot.bond_b.len())
            .min(a.len())
            .min(b.len());
        a[..count].copy_from_slice(&self.snapshot.bond_a[..count]);
        b[..count].copy_from_slice(&self.snapshot.bond_b[..count]);
        count
    }

    /// 把能量场写入调用方提供的数组，返回写入的单元数。
    pub fn copy_field(&mut self, out: &mut [u8]) -> usize {
        self.world.snapshot_into(&mut self.snapshot);
        let snapshot = &self.snapshot;
        let count = snapshot.field.len().min(out.len());
        out[..count].copy_from_slice(&snapshot.field[..count]);
        count
    }

    pub fn stats(&self) -> JsValue {
        let stats = self.world.stats();
        let object = Object::new();
        set(&object, "tick", JsValue::from_f64(stats.tick as f64));
        set(
            &object,
            "population",
            JsValue::from_f64(stats.population as f64),
        );
        set(&object, "births", JsValue::from_f64(stats.births as f64));
        set(&object, "deaths", JsValue::from_f64(stats.deaths as f64));
        set(
            &object,
            "fieldEnergy",
            JsValue::from_f64(stats.field_energy),
        );
        set(
            &object,
            "particleEnergy",
            JsValue::from_f64(stats.particle_energy),
        );
        set(
            &object,
            "meanEnergy",
            JsValue::from_f64(stats.mean_energy as f64),
        );
        set(&object, "meanAge", JsValue::from_f64(stats.mean_age as f64));
        set(&object, "maxAge", JsValue::from_f64(stats.max_age as f64));
        set(&object, "bonds", JsValue::from_f64(stats.bonds as f64));
        set(&object, "kills", JsValue::from_f64(stats.kills as f64));
        set(
            &object,
            "meanTurn",
            JsValue::from_f64(stats.mean_turn as f64),
        );
        object.into()
    }

    pub fn inspect(&self, id: u32) -> JsValue {
        let Some(detail) = self.world.inspect(id) else {
            return JsValue::NULL;
        };
        let object = Object::new();
        set(&object, "id", JsValue::from_f64(detail.id as f64));
        set(&object, "energy", JsValue::from_f64(detail.energy as f64));
        set(&object, "age", JsValue::from_f64(detail.age as f64));
        set(&object, "hue", JsValue::from_f64(detail.hue as f64));
        set(&object, "size", JsValue::from_f64(detail.size as f64));
        set(
            &object,
            "metabolism",
            JsValue::from_f64(detail.metabolism as f64),
        );
        set(
            &object,
            "mutation",
            JsValue::from_f64(detail.mutation as f64),
        );
        set(&object, "split", JsValue::from_f64(detail.split as f64));
        set(&object, "thrust", JsValue::from_f64(detail.thrust as f64));
        set(&object, "gate", JsValue::from_f64(detail.gate as f64));
        set(&object, "bonds", JsValue::from_f64(detail.bonds as f64));
        set(&object, "x", JsValue::from_f64(detail.position.x as f64));
        set(&object, "y", JsValue::from_f64(detail.position.y as f64));
        set(&object, "vx", JsValue::from_f64(detail.velocity.x as f64));
        set(&object, "vy", JsValue::from_f64(detail.velocity.y as f64));
        object.into()
    }
}

fn set(object: &Object, key: &str, value: JsValue) {
    let _ = js_sys::Reflect::set(object, &JsValue::from_str(key), &value);
}
