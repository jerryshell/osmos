use std::f32::consts::TAU;

use osmos_core::{wrap_position, Genome, Rng, Vec2, HIDDEN, INPUTS};

use crate::config::SimConfig;
use crate::density::DensityGrid;
use crate::field::Field;
use crate::particle::Particle;
use crate::snapshot::{Snapshot, Stats};

const DRAG: f32 = 0.92;
const DIRECTION_OFFSET: f32 = 0.02;
const CHILD_FRACTION: f32 = 0.45;
const CHILD_OFFSET: f32 = 0.006;

/// 单体检查数据。
#[derive(Clone, Copy, Debug)]
pub struct Inspect {
    pub id: u32,
    pub position: Vec2,
    pub velocity: Vec2,
    pub energy: f32,
    pub age: u32,
    pub hue: f32,
    pub size: f32,
    pub metabolism: f32,
    pub mutation: f32,
    pub split: f32,
    pub thrust: f32,
    pub gate: f32,
}

/// 连续生态世界。没有回合，没有适应度函数。
pub struct World {
    config: SimConfig,
    tick: u64,
    field: Field,
    particles: Vec<Particle>,
    genomes: Vec<Genome>,
    free_genomes: Vec<u32>,
    alive: usize,
    free: Vec<u32>,
    density: DensityGrid,
    rng: Rng,
    births: u64,
    deaths: u64,
    dissipated: f64,
    next_id: u32,
    birth_requests: Vec<u32>,
}

impl World {
    pub fn new(config: SimConfig) -> Self {
        config.validate();
        let mut world = Self {
            field: Field::new(config.field_side, config.initial_field),
            particles: Vec::with_capacity(config.max_particles),
            genomes: Vec::with_capacity(config.max_particles),
            free_genomes: Vec::new(),
            alive: 0,
            free: Vec::new(),
            density: DensityGrid::new(),
            rng: Rng::new(config.seed),
            births: 0,
            deaths: 0,
            dissipated: 0.0,
            next_id: 1,
            birth_requests: Vec::new(),
            tick: 0,
            config,
        };
        world.seed_field();
        for _ in 0..world.config.particles {
            world.spawn_random();
        }
        world
    }

    pub fn reset(&mut self, seed: u64) {
        let mut config = self.config;
        config.seed = seed;
        *self = Self::new(config);
    }

    pub fn config(&self) -> &SimConfig {
        &self.config
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn population(&self) -> usize {
        self.alive
    }

    pub fn capacity(&self) -> usize {
        self.config.max_particles
    }

    pub fn field_cells(&self) -> &[f32] {
        self.field.cells()
    }

    pub fn field_side(&self) -> usize {
        self.field.side()
    }

    pub fn total_energy(&self) -> f64 {
        let particle_energy: f64 = self
            .particles
            .iter()
            .filter(|particle| particle.alive)
            .map(|particle| particle.energy.max(0.0) as f64)
            .sum();
        self.field.sum() + particle_energy
    }

    pub fn dissipated(&self) -> f64 {
        self.dissipated
    }

    pub fn stats(&self) -> Stats {
        let mut particle_energy = 0.0_f64;
        let mut age_sum = 0.0_f64;
        let mut max_age = 0;
        for particle in &self.particles {
            if !particle.alive {
                continue;
            }
            particle_energy += particle.energy.max(0.0) as f64;
            age_sum += particle.age as f64;
            max_age = max_age.max(particle.age);
        }
        let population = self.alive.max(1) as f64;
        Stats {
            tick: self.tick,
            population: self.alive,
            births: self.births,
            deaths: self.deaths,
            field_energy: self.field.sum(),
            particle_energy,
            mean_energy: (particle_energy / population) as f32,
            mean_age: (age_sum / population) as f32,
            max_age,
            dissipated: self.dissipated,
        }
    }

    pub fn snapshot_into(&self, out: &mut Snapshot) {
        out.clear(self.field.side());
        out.tick = self.tick;
        for particle in &self.particles {
            if !particle.alive {
                continue;
            }
            let genome = &self.genomes[particle.genome as usize];
            out.ids.push(particle.id);
            out.xs.push(particle.position.x);
            out.ys.push(particle.position.y);
            out.vx.push(particle.velocity.x);
            out.vy.push(particle.velocity.y);
            out.energy.push(particle.energy);
            out.size
                .push(genome.size * (0.6 + particle.energy.min(2.0).sqrt() * 0.35));
            out.hue.push(genome.hue);
            out.age.push(particle.age as f32);
        }
        let inverse_cap = 1.0 / self.config.field_cap;
        for (index, cell) in self.field.cells().iter().enumerate() {
            // 平方映射压低常见值，只让能量高的区域发亮。
            out.field[index] = ((*cell * inverse_cap).clamp(0.0, 1.0).powf(1.5) * 255.0) as u8;
        }
        out.stats = self.stats();
    }

    pub fn inspect(&self, id: u32) -> Option<Inspect> {
        let particle = self
            .particles
            .iter()
            .find(|particle| particle.alive && particle.id == id)?;
        let genome = &self.genomes[particle.genome as usize];
        Some(Inspect {
            id: particle.id,
            position: particle.position,
            velocity: particle.velocity,
            energy: particle.energy,
            age: particle.age,
            hue: genome.hue,
            size: genome.size,
            metabolism: genome.metabolism,
            mutation: genome.mutation,
            split: genome.split,
            thrust: particle.thrust.length() / self.config.force,
            gate: particle.gate,
        })
    }

    /// 推进一步。顺序固定：光照、扩散、感知、运动、代谢、死亡、分裂。
    pub fn step(&mut self) {
        self.field
            .produce(self.config.production, self.config.field_cap);
        self.field.diffuse(self.config.diffusion);
        self.rebuild_density();

        for slot in 0..self.particles.len() {
            if self.particles[slot].alive {
                self.step_particle(slot);
            }
        }

        let mut requests = std::mem::take(&mut self.birth_requests);
        for parent in requests.iter().copied() {
            self.spawn_child(parent as usize);
        }
        requests.clear();
        self.birth_requests = requests;

        self.tick += 1;
    }

    pub fn step_n(&mut self, steps: u32) {
        for _ in 0..steps {
            self.step();
        }
    }

    fn seed_field(&mut self) {
        let mut rng = Rng::new(self.config.seed ^ 0xA5A5_5A5A);
        for _ in 0..28 {
            let center = Vec2::new(rng.next_f32(), rng.next_f32());
            let radius = rng.range(0.04, 0.14);
            let amplitude = rng.range(0.15, 0.5);
            self.field.add_blob(center, radius, amplitude);
        }
    }

    fn add_genome(&mut self, genome: Genome) -> u32 {
        if let Some(index) = self.free_genomes.pop() {
            self.genomes[index as usize] = genome;
            index
        } else {
            let index = self.genomes.len() as u32;
            self.genomes.push(genome);
            index
        }
    }

    fn spawn_random(&mut self) {
        let position = Vec2::new(self.rng.next_f32(), self.rng.next_f32());
        let genome = Genome::random(&mut self.rng);
        let genome = self.add_genome(genome);
        let energy = self.config.initial_energy;
        let age = self.rng.below(self.config.max_age as usize / 2) as u32;
        let particle = Particle {
            id: self.next_id,
            position,
            velocity: Vec2::ZERO,
            energy,
            age,
            genome,
            state: [0.0; HIDDEN],
            thrust: Vec2::ZERO,
            gate: 0.5,
            alive: true,
        };
        self.next_id += 1;
        self.alive += 1;
        if let Some(slot) = self.free.pop() {
            self.particles[slot as usize] = particle;
        } else {
            self.particles.push(particle);
        }
    }

    fn spawn_child(&mut self, parent: usize) {
        if self.alive >= self.config.max_particles {
            return;
        }
        let parent_genome = self.genomes[self.particles[parent].genome as usize].clone();
        let child_genome = parent_genome.mutated(&mut self.rng);
        let child_genome = self.add_genome(child_genome);
        let parent_position = self.particles[parent].position;
        let child_energy = self.particles[parent].energy * CHILD_FRACTION;
        if child_energy <= 0.0 {
            return;
        }
        self.particles[parent].energy -= child_energy + self.config.birth_cost;
        self.field.deposit(parent_position, self.config.birth_cost);
        if self.particles[parent].energy < 0.0 {
            self.particles[parent].energy = 0.0;
        }

        let angle = self.rng.range(0.0, TAU);
        let position =
            wrap_position(parent_position + Vec2::new(angle.cos(), angle.sin()) * CHILD_OFFSET);
        let particle = Particle {
            id: self.next_id,
            position,
            velocity: Vec2::ZERO,
            energy: child_energy,
            age: 0,
            genome: child_genome,
            state: [0.0; HIDDEN],
            thrust: Vec2::ZERO,
            gate: 0.5,
            alive: true,
        };
        self.next_id += 1;
        self.alive += 1;
        self.births += 1;
        if let Some(slot) = self.free.pop() {
            self.particles[slot as usize] = particle;
        } else {
            self.particles.push(particle);
        }
    }

    fn rebuild_density(&mut self) {
        self.density.clear();
        for particle in &self.particles {
            if particle.alive {
                self.density.add(particle.position);
            }
        }
    }

    fn step_particle(&mut self, slot: usize) {
        let config = self.config;
        let mut inputs = [0.0; INPUTS];
        self.sense(slot, &mut inputs);

        let genome_index = self.particles[slot].genome as usize;
        let outputs = self.genomes[genome_index].think(&inputs, &mut self.particles[slot].state);

        let force = self.genomes[genome_index].thrust * config.force;
        let metabolism = self.genomes[genome_index].metabolism;
        let split = self.genomes[genome_index].split;

        let (position, thrust_magnitude) = {
            let particle = &mut self.particles[slot];
            let thrust = Vec2::new(outputs[0], outputs[1]) * force;
            particle.thrust = thrust;
            particle.gate = 0.5 + 0.5 * outputs[2];
            particle.velocity = (particle.velocity + thrust) * DRAG;
            particle.velocity = particle.velocity.clamp_length(config.max_speed);
            particle.position = wrap_position(particle.position + particle.velocity);
            particle.age += 1;
            (particle.position, thrust.length() / config.force)
        };

        let gate = self.particles[slot].gate;
        let current_energy = self.particles[slot].energy;
        // 能量充足时降低摄取，避免在数量上限处无限积累。
        let satiation = 1.0 - 0.9 * (current_energy / (split * 2.0)).min(1.0);
        let taken = self
            .field
            .take(position, config.uptake * gate.clamp(0.0, 1.0) * satiation);

        let (energy, age) = {
            let particle = &mut self.particles[slot];
            let cost = config.base_cost * metabolism + config.move_cost * thrust_magnitude;
            let available = particle.energy + taken;
            particle.energy = (available - cost).max(0.0);
            self.dissipated += (available - particle.energy).max(0.0) as f64;
            (particle.energy, particle.age)
        };

        if energy <= 0.0 || age > config.max_age {
            self.kill(slot);
            return;
        }

        if energy > split && age >= config.reproduce_age {
            self.birth_requests.push(slot as u32);
        }
    }

    fn kill(&mut self, slot: usize) {
        let (position, remaining, genome) = {
            let particle = &mut self.particles[slot];
            if !particle.alive {
                return;
            }
            particle.alive = false;
            (particle.position, particle.energy.max(0.0), particle.genome)
        };
        self.field.deposit(position, remaining);
        self.free.push(slot as u32);
        self.free_genomes.push(genome);
        self.alive = self.alive.saturating_sub(1);
        self.deaths += 1;
    }

    fn sense(&mut self, slot: usize, inputs: &mut [f32; INPUTS]) {
        let config = self.config;
        let position = self.particles[slot].position;
        let energy = self.particles[slot].energy;
        let age = self.particles[slot].age;
        let velocity = self.particles[slot].velocity;
        let split = self.genomes[self.particles[slot].genome as usize].split;

        let here = self.field.sample(position);
        let north = self
            .field
            .sample(Vec2::new(position.x, position.y + DIRECTION_OFFSET));
        let south = self
            .field
            .sample(Vec2::new(position.x, position.y - DIRECTION_OFFSET));
        let east = self
            .field
            .sample(Vec2::new(position.x + DIRECTION_OFFSET, position.y));
        let west = self
            .field
            .sample(Vec2::new(position.x - DIRECTION_OFFSET, position.y));

        let density = self.density.at(position);
        let density_north = self.density.offset(position, 0.0, DIRECTION_OFFSET);
        let density_south = self.density.offset(position, 0.0, -DIRECTION_OFFSET);
        let density_east = self.density.offset(position, DIRECTION_OFFSET, 0.0);
        let density_west = self.density.offset(position, -DIRECTION_OFFSET, 0.0);

        let normalize = |value: f32| (value * 2.0 - 1.0).clamp(-1.0, 1.0);

        inputs[0] = (energy / split.max(0.1)).clamp(0.0, 2.0) * 0.5;
        inputs[1] = (age as f32 / config.max_age as f32).clamp(0.0, 1.0);
        inputs[2] = normalize(here);
        inputs[3] = normalize(north);
        inputs[4] = normalize(south);
        inputs[5] = normalize(east);
        inputs[6] = normalize(west);
        inputs[7] = density;
        inputs[8] = density_north;
        inputs[9] = density_south;
        inputs[10] = density_east;
        inputs[11] = density_west;
        inputs[12] = velocity.x / config.max_speed;
        inputs[13] = velocity.y / config.max_speed;
        inputs[14] = (east - west).clamp(-1.0, 1.0);
        inputs[15] = (north - south).clamp(-1.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> SimConfig {
        SimConfig {
            seed: 42,
            particles: 200,
            max_particles: 512,
            field_side: 64,
            production: 0.0,
            initial_field: 0.6,
            max_age: 2000,
            ..SimConfig::default()
        }
    }

    #[test]
    fn energy_is_conserved_without_light() {
        let mut world = World::new(test_config());
        let initial = world.total_energy();
        world.step_n(300);
        let total = world.total_energy() + world.dissipated();
        let relative = (total - initial).abs() / initial;
        assert!(relative < 1e-6, "relative drift {relative}");
    }

    #[test]
    fn population_stays_within_capacity() {
        let mut world = World::new(SimConfig {
            max_particles: 300,
            field_side: 48,
            ..test_config()
        });
        for _ in 0..2000 {
            world.step();
            assert!(world.population() <= 300);
            assert!(world.stats().mean_energy.is_finite());
        }
    }

    #[test]
    fn same_seed_gives_same_state() {
        let mut a = World::new(test_config());
        let mut b = World::new(test_config());
        a.step_n(200);
        b.step_n(200);
        let mut first = Snapshot::new(a.field_side());
        let mut second = Snapshot::new(b.field_side());
        a.snapshot_into(&mut first);
        b.snapshot_into(&mut second);
        assert_eq!(first.ids, second.ids);
        assert_eq!(first.energy, second.energy);
        assert_eq!(first.xs, second.xs);
        assert_eq!(first.field, second.field);
    }

    #[test]
    fn births_happen_when_energy_allows() {
        let mut world = World::new(SimConfig {
            particles: 64,
            max_particles: 512,
            field_side: 48,
            uptake: 0.05,
            base_cost: 0.001,
            initial_field: 0.9,
            ..test_config()
        });
        world.step_n(400);
        assert!(world.stats().births > 0, "no births in 400 steps");
    }
}
