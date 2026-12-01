use std::f32::consts::TAU;

use osmos_core::{wrap_position, Genome, Rng, Vec2, HIDDEN, INPUTS};

use crate::config::SimConfig;
use crate::density::DensityGrid;
use crate::field::Field;
use crate::neighbors::Neighbors;
use crate::particle::{Particle, MAX_BONDS};
use crate::snapshot::{Snapshot, Stats};

const DRAG: f32 = 0.92;
const DIRECTION_OFFSET: f32 = 0.02;
const CHILD_FRACTION: f32 = 0.45;
const CHILD_OFFSET: f32 = 0.006;

const BOND_RANGE: f32 = 0.02;
const BOND_REST: f32 = 0.012;
const BOND_LIMIT: f32 = 0.06;
const BOND_STIFFNESS: f32 = 0.35;
const BOND_COST: f32 = 0.0004;
const BOND_ACTION_COST: f32 = 0.004;
const BOND_COOLDOWN: u8 = 24;

const SHARE_AMOUNT: f32 = 0.004;
const SHARE_COST: f32 = 0.002;
const SHARE_FLOOR: f32 = 0.8;

const NEIGHBOR_RANGE: f32 = 0.05;
const ACTION_THRESHOLD: f32 = 0.35;
const FLASH_TICKS: u8 = 14;

/// 漂移能量热点。
#[derive(Clone, Copy, Debug)]
struct Source {
    position: Vec2,
    velocity: Vec2,
    radius: f32,
}

/// 短命的吸取事件，用于渲染。
#[derive(Clone, Copy, Debug)]
struct Feed {
    a: Vec2,
    b: Vec2,
    ttl: u8,
}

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
    pub bonds: u8,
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
    neighbors: Neighbors,
    scratch: Vec<u32>,
    rng: Rng,
    births: u64,
    deaths: u64,
    dissipated: f64,
    next_id: u32,
    birth_requests: Vec<u32>,
    sources: Vec<Source>,
    kills: u64,
    bites: u64,
    turn_total: f64,
    turn_count: u64,
    generated: f64,
    decayed: f64,
    feeds: Vec<Feed>,
    chase: u64,
    chase_samples: u64,
    flee: u64,
    flee_samples: u64,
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
            neighbors: Neighbors::new(),
            scratch: Vec::new(),
            rng: Rng::new(config.seed),
            births: 0,
            deaths: 0,
            dissipated: 0.0,
            next_id: 1,
            birth_requests: Vec::new(),
            sources: Vec::new(),
            kills: 0,
            bites: 0,
            turn_total: 0.0,
            turn_count: 0,
            generated: 0.0,
            decayed: 0.0,
            feeds: Vec::new(),
            chase: 0,
            chase_samples: 0,
            flee: 0,
            flee_samples: 0,
            tick: 0,
            config,
        };
        world.seed_field();
        world.seed_sources();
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

    pub fn generated(&self) -> f64 {
        self.generated
    }

    pub fn decayed(&self) -> f64 {
        self.decayed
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
        let bonds: usize = self
            .particles
            .iter()
            .filter(|particle| particle.alive)
            .map(|particle| particle.bond_count as usize)
            .sum();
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
            bonds: bonds / 2,
            kills: self.kills,
            bites: self.bites,
            mean_turn: if self.turn_count > 0 {
                (self.turn_total / self.turn_count as f64) as f32
            } else {
                0.0
            },
            chase_rate: rate(self.chase, self.chase_samples),
            flee_rate: rate(self.flee, self.flee_samples),
            dissipated: self.dissipated,
        }
    }

    pub fn snapshot_into(&self, out: &mut Snapshot) {
        out.clear(self.field.side());
        out.tick = self.tick;
        let mut index_of = vec![u32::MAX; self.particles.len()];
        let mut alive_index = 0_u32;
        for (slot, particle) in self.particles.iter().enumerate() {
            if particle.alive {
                index_of[slot] = alive_index;
                alive_index += 1;
            }
        }
        for (slot, particle) in self.particles.iter().enumerate() {
            if !particle.alive {
                continue;
            }
            let count = particle.bond_count as usize;
            for &partner in particle.bonds.iter().take(count) {
                let other = partner as usize;
                if other > slot && index_of[other] != u32::MAX {
                    out.bond_a.push(index_of[slot]);
                    out.bond_b.push(index_of[other]);
                }
            }
            let genome = &self.genomes[particle.genome as usize];
            out.ids.push(particle.id);
            out.xs.push(particle.position.x);
            out.ys.push(particle.position.y);
            out.vx.push(particle.velocity.x);
            out.vy.push(particle.velocity.y);
            out.energy.push(particle.energy);
            out.size.push(particle.radius());
            out.hue.push(genome.hue);
            out.age.push(particle.age as f32);
            out.flash.push(particle.flash);
        }
        let inverse_cap = 1.0 / self.config.field_cap;
        for (index, cell) in self.field.cells().iter().enumerate() {
            // 平方映射压低常见值，只让能量高的区域发亮。
            out.field[index] = ((*cell * inverse_cap).clamp(0.0, 1.0).powf(1.5) * 255.0) as u8;
        }
        for feed in &self.feeds {
            out.feeds.push(feed.a.x);
            out.feeds.push(feed.a.y);
            out.feeds.push(feed.b.x);
            out.feeds.push(feed.b.y);
            out.feeds.push(feed.ttl as f32 / 5.0);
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
            bonds: particle.bond_count,
        })
    }

    /// 推进一步。顺序固定：光照、扩散、感知、运动、代谢、死亡、分裂。
    pub fn step(&mut self) {
        self.update_sources();
        self.field
            .produce(self.config.production, self.config.field_cap);
        self.field.diffuse(self.config.diffusion);
        self.rebuild_density();
        self.rebuild_neighbors();
        self.apply_bonds();

        for slot in 0..self.particles.len() {
            if self.particles[slot].alive {
                self.step_particle(slot);
            }
        }

        self.resolve_contacts();
        for feed in &mut self.feeds {
            feed.ttl = feed.ttl.saturating_sub(1);
        }
        self.feeds.retain(|feed| feed.ttl > 0);
        for particle in &mut self.particles {
            if particle.flash > 0 {
                particle.flash -= 1;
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

    fn seed_sources(&mut self) {
        let count = self.config.sources.max(1);
        for index in 0..count {
            let angle =
                index as f32 / count as f32 * std::f32::consts::TAU + self.rng.range(-0.2, 0.2);
            let distance = 0.24 + self.rng.range(-0.05, 0.05);
            let position = wrap_position(Vec2::new(
                0.5 + angle.cos() * distance,
                0.5 + angle.sin() * distance,
            ));
            let velocity = Vec2::new(-angle.sin(), angle.cos()) * self.config.source_speed;
            self.sources.push(Source {
                position,
                velocity,
                radius: self.config.source_radius,
            });
            self.field
                .add_disc(position, self.config.source_radius, 0.8);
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
        let heading = self.rng.range(0.0, std::f32::consts::TAU);
        let size = self.genomes[genome as usize].size;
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
            heading,
            size,
            aggression: 0.0,
            flash: 0,
            bonds: [0; MAX_BONDS],
            bond_count: 0,
            cooldown: 0,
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
            // 满员时替换能量最低的个体，让能量直接决定繁殖机会。
            let weakest = self
                .particles
                .iter()
                .enumerate()
                .filter(|(index, particle)| particle.alive && *index != parent)
                .min_by(|a, b| a.1.energy.total_cmp(&b.1.energy))
                .map(|(index, _)| index);
            let Some(slot) = weakest else {
                return;
            };
            self.kill(slot);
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
        let size = self.genomes[child_genome as usize].size;
        let heading = self.particles[parent].heading + self.rng.range(-0.4, 0.4);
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
            heading,
            size,
            aggression: 0.0,
            flash: 0,
            bonds: [0; MAX_BONDS],
            bond_count: 0,
            cooldown: 0,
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
        let steer_prey = self.genomes[genome_index].steer_prey;
        let steer_threat = self.genomes[genome_index].steer_threat;

        let proximity = inputs[18];
        let bearing_sin = inputs[20];
        let relative = inputs[21];
        let mut steering = outputs[0];
        if proximity > 0.2 {
            if relative < -0.1 {
                steering += steer_prey * bearing_sin * proximity;
            } else if relative > 0.1 {
                steering += steer_threat * bearing_sin * proximity;
            }
        }
        let steering = steering.clamp(-1.0, 1.0);

        let (turn, position, thrust_magnitude) = {
            let particle = &mut self.particles[slot];
            let turn = steering * config.max_turn;
            particle.heading = (particle.heading + turn).rem_euclid(std::f32::consts::TAU);
            let kick = 0.25 + 0.75 * ((outputs[1] + 1.0) * 0.5);
            let direction = Vec2::new(particle.heading.cos(), particle.heading.sin());
            let thrust = direction * (force * kick);
            particle.thrust = thrust;
            particle.gate = 0.5 + 0.5 * outputs[2];
            particle.aggression = outputs[5];
            particle.velocity = (particle.velocity + thrust) * DRAG;
            particle.velocity = particle.velocity.clamp_length(config.max_speed);
            particle.position = wrap_position(particle.position + particle.velocity);
            particle.age += 1;
            (turn.abs(), particle.position, kick)
        };
        self.turn_total += turn as f64;
        self.turn_count += 1;

        if proximity > 0.2 {
            if relative < -0.1 {
                self.chase_samples += 1;
                if turn.abs() > 0.01 && turn.signum() == bearing_sin.signum() {
                    self.chase += 1;
                }
            } else if relative > 0.1 {
                self.flee_samples += 1;
                if turn.abs() > 0.01 && turn.signum() == -bearing_sin.signum() {
                    self.flee += 1;
                }
            }
        }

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

        self.act(slot, &outputs);
    }

    /// 结合、分享和攻击。三者都消耗能量，转移保持守恒。
    fn act(&mut self, slot: usize, outputs: &[f32; 6]) {
        let cooldown = self.particles[slot].cooldown;
        if cooldown > 0 {
            self.particles[slot].cooldown = cooldown - 1;
        }

        if outputs[4] > ACTION_THRESHOLD {
            self.share(slot);
        }

        if cooldown == 0 && outputs[3] > ACTION_THRESHOLD {
            let bonds = self.particles[slot].bond_count;
            if bonds < MAX_BONDS as u8 && self.try_bond(slot) {
                self.particles[slot].cooldown = BOND_COOLDOWN;
            }
        }
    }

    fn try_bond(&mut self, slot: usize) -> bool {
        let position = self.particles[slot].position;
        let mut found = std::mem::take(&mut self.scratch);
        self.neighbors.query(position, &mut found);

        let mut best: Option<usize> = None;
        let mut best_distance = BOND_RANGE * BOND_RANGE;
        for &index in &found {
            let index = index as usize;
            if index == slot || !self.particles[index].alive {
                continue;
            }
            if self.particles[index].bond_count >= MAX_BONDS as u8 {
                continue;
            }
            if self.bonded(slot, index) {
                continue;
            }
            let delta = osmos_core::wrap_delta(Vec2::new(
                self.particles[index].position.x - position.x,
                self.particles[index].position.y - position.y,
            ));
            let distance = delta.length_squared();
            if distance < best_distance {
                best_distance = distance;
                best = Some(index);
            }
        }
        self.scratch = found;

        let Some(other) = best else {
            return false;
        };
        self.add_bond(slot, other);
        let charge = BOND_ACTION_COST.min(self.particles[slot].energy);
        self.particles[slot].energy -= charge;
        self.dissipated += charge as f64;
        true
    }

    /// 把能量平分给已结合的邻居。
    fn share(&mut self, slot: usize) {
        let bonds = self.particles[slot].bond_count as usize;
        if bonds == 0 {
            return;
        }
        let partners = self.particles[slot].bonds;
        for &partner in partners.iter().take(bonds) {
            let partner = partner as usize;
            if !self.particles[partner].alive {
                continue;
            }
            let available = self.particles[slot].energy - SHARE_FLOOR;
            if available <= SHARE_AMOUNT {
                return;
            }
            self.particles[slot].energy -= SHARE_AMOUNT;
            self.particles[partner].energy += SHARE_AMOUNT;
            self.dissipated += SHARE_COST as f64;
            self.particles[slot].energy = (self.particles[slot].energy - SHARE_COST).max(0.0);
        }
    }

    fn update_sources(&mut self) {
        let config = self.config;
        for source in &mut self.sources {
            source.position = wrap_position(source.position + source.velocity);
        }
        let before = self.field.sum();
        let sources = self.sources.clone();
        for source in sources {
            self.field
                .add_disc(source.position, source.radius, config.source_rate);
        }
        let after_add = self.field.sum();
        self.generated += after_add - before;
        self.field.decay(config.decay);
        self.decayed += after_add - self.field.sum();
    }

    /// 接触事件：推开重叠，能量差足够时持续吸取，吸干即捕食。
    fn resolve_contacts(&mut self) {
        let config = self.config;
        for a in 0..self.particles.len() {
            if !self.particles[a].alive {
                continue;
            }
            let position = self.particles[a].position;
            let mut found = std::mem::take(&mut self.scratch);
            self.neighbors.query(position, &mut found);

            for &index in &found {
                let b = index as usize;
                if b <= a || !self.particles[b].alive || self.bonded(a, b) {
                    continue;
                }
                let delta = osmos_core::wrap_delta(Vec2::new(
                    self.particles[b].position.x - self.particles[a].position.x,
                    self.particles[b].position.y - self.particles[a].position.y,
                ));
                let distance = delta.length();
                let reach = self.particles[a].radius() + self.particles[b].radius();
                if distance >= reach {
                    continue;
                }

                let direction = if distance > 1e-6 {
                    delta * (1.0 / distance)
                } else {
                    Vec2::new(1.0, 0.0)
                };
                let push = (reach - distance) * 0.5;
                self.particles[a].position =
                    wrap_position(self.particles[a].position - direction * push);
                self.particles[b].position =
                    wrap_position(self.particles[b].position + direction * push);

                let ago = self.particles[a].energy;
                let bgo = self.particles[b].energy;
                if ago > bgo * config.contact_ratio {
                    self.drain(a, b, config.contact_drain);
                } else if bgo > ago * config.contact_ratio {
                    self.drain(b, a, config.contact_drain);
                }
            }
            self.scratch = found;
        }
    }

    /// `predator` 从 `prey` 吸取能量，并标记高亮。
    fn drain(&mut self, predator: usize, prey: usize, base: f32) {
        let aggression = self.particles[predator].aggression.max(0.0);
        let amount = (base * (1.0 + aggression)).min(self.particles[prey].energy);
        if amount <= 0.0 {
            return;
        }
        self.bites += 1;
        self.particles[prey].energy -= amount;
        self.particles[predator].energy += amount * 0.8;
        self.dissipated += amount as f64 * 0.2;

        // 被吸取时的惊退反射：猎物弹开，捕食者轻微反冲。
        let delta = osmos_core::wrap_delta(Vec2::new(
            self.particles[prey].position.x - self.particles[predator].position.x,
            self.particles[prey].position.y - self.particles[predator].position.y,
        ));
        let direction = if delta.length_squared() > 1e-12 {
            delta.normalize_or_zero()
        } else {
            Vec2::new(1.0, 0.0)
        };
        self.particles[prey].velocity += direction * 0.0009;
        self.particles[predator].velocity -= direction * 0.0003;
        if self.feeds.len() < 96 {
            self.feeds.push(Feed {
                a: self.particles[predator].position,
                b: self.particles[prey].position,
                ttl: 5,
            });
        }
        if self.particles[prey].energy <= 0.0 {
            self.particles[predator].flash = FLASH_TICKS;
            self.kill(prey);
            self.kills += 1;
        }
    }

    fn bonded(&self, a: usize, b: usize) -> bool {
        let particle = &self.particles[a];
        particle.bonds[..particle.bond_count as usize].contains(&(b as u32))
    }

    fn add_bond(&mut self, a: usize, b: usize) {
        let count_a = self.particles[a].bond_count as usize;
        let count_b = self.particles[b].bond_count as usize;
        if count_a >= MAX_BONDS || count_b >= MAX_BONDS {
            return;
        }
        self.particles[a].bonds[count_a] = b as u32;
        self.particles[a].bond_count += 1;
        self.particles[b].bonds[count_b] = a as u32;
        self.particles[b].bond_count += 1;
    }

    fn break_bond(&mut self, a: usize, b: usize) {
        remove_bond(&mut self.particles[a], b as u32);
        remove_bond(&mut self.particles[b], a as u32);
    }

    /// 弹簧力把结合的质体拉在一起，并检查断开条件。
    fn apply_bonds(&mut self) {
        let mut broken: Vec<(usize, usize)> = Vec::new();
        for a in 0..self.particles.len() {
            if !self.particles[a].alive {
                continue;
            }
            let count = self.particles[a].bond_count as usize;
            let partners = self.particles[a].bonds;
            for &partner in partners.iter().take(count) {
                let b = partner as usize;
                if b <= a {
                    continue;
                }
                if !self.particles[b].alive {
                    broken.push((a, b));
                    continue;
                }
                let delta = osmos_core::wrap_delta(Vec2::new(
                    self.particles[b].position.x - self.particles[a].position.x,
                    self.particles[b].position.y - self.particles[a].position.y,
                ));
                let distance = delta.length();
                if distance > BOND_LIMIT {
                    broken.push((a, b));
                    continue;
                }
                let pull = (distance - BOND_REST) * BOND_STIFFNESS;
                let direction = delta.normalize_or_zero();
                self.particles[a].velocity += direction * pull;
                self.particles[b].velocity -= direction * pull;
                for index in [a, b] {
                    let charge = BOND_COST.min(self.particles[index].energy);
                    self.particles[index].energy -= charge;
                    self.dissipated += charge as f64;
                }
            }
        }
        for (a, b) in broken {
            self.break_bond(a, b);
        }
    }

    fn rebuild_neighbors(&mut self) {
        self.neighbors.clear();
        for (index, particle) in self.particles.iter().enumerate() {
            if particle.alive {
                self.neighbors.insert(index, particle.position);
            }
        }
    }

    fn kill(&mut self, slot: usize) {
        let (position, remaining, genome, bonds, bond_count) = {
            let particle = &mut self.particles[slot];
            if !particle.alive {
                return;
            }
            particle.alive = false;
            particle.flash = 0;
            (
                particle.position,
                particle.energy.max(0.0),
                particle.genome,
                particle.bonds,
                particle.bond_count,
            )
        };
        for &partner in bonds.iter().take(bond_count as usize) {
            remove_bond(&mut self.particles[partner as usize], slot as u32);
        }
        self.particles[slot].bond_count = 0;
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

        let mut found = std::mem::take(&mut self.scratch);
        self.neighbors.query(position, &mut found);
        let mut nearest_distance = f32::MAX;
        let mut nearest_energy = 0.0;
        let mut nearest_delta = Vec2::ZERO;
        for &index in &found {
            let index = index as usize;
            if index == slot || !self.particles[index].alive {
                continue;
            }
            let delta = osmos_core::wrap_delta(Vec2::new(
                self.particles[index].position.x - position.x,
                self.particles[index].position.y - position.y,
            ));
            let distance = delta.length_squared();
            if distance < nearest_distance {
                nearest_distance = distance;
                nearest_energy = self.particles[index].energy;
                nearest_delta = delta;
            }
        }
        self.scratch = found;

        let heading = self.particles[slot].heading;
        let (proximity, bearing_cos, bearing_sin) = if nearest_distance < f32::MAX {
            let distance = nearest_distance.sqrt();
            if distance > NEIGHBOR_RANGE {
                (0.0, 0.0, 0.0)
            } else {
                let direction = nearest_delta.normalize_or_zero();
                (
                    1.0 - distance / NEIGHBOR_RANGE,
                    direction.dot(Vec2::new(heading.cos(), heading.sin())),
                    heading.cos() * direction.y - heading.sin() * direction.x,
                )
            }
        } else {
            (0.0, 0.0, 0.0)
        };

        let bond_count = self.particles[slot].bond_count as usize;
        inputs[16] = bond_count as f32 / MAX_BONDS as f32;
        inputs[17] = if bond_count == 0 {
            0.0
        } else {
            let partners = self.particles[slot].bonds;
            let mut total = 0.0;
            for &partner in partners.iter().take(bond_count) {
                total += self.particles[partner as usize].energy;
            }
            ((total / bond_count as f32) - energy).clamp(-4.0, 4.0) / 4.0
        };

        inputs[18] = proximity.clamp(0.0, 1.0);
        inputs[19] = bearing_cos.clamp(-1.0, 1.0);
        inputs[20] = bearing_sin.clamp(-1.0, 1.0);
        inputs[21] = if nearest_distance < f32::MAX {
            ((nearest_energy - energy) / 4.0).clamp(-1.0, 1.0)
        } else {
            0.0
        };
    }
}

fn rate(count: u64, samples: u64) -> f32 {
    if samples == 0 {
        0.0
    } else {
        count as f32 / samples as f32
    }
}

fn remove_bond(particle: &mut Particle, partner: u32) {
    let count = particle.bond_count as usize;
    if let Some(position) = particle.bonds[..count]
        .iter()
        .position(|&value| value == partner)
    {
        particle.bonds[position] = particle.bonds[count - 1];
        particle.bond_count -= 1;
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
        let total = world.total_energy() + world.dissipated() + world.decayed() - world.generated();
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
        assert_eq!(first.bond_a, second.bond_a);
        assert_eq!(first.bond_b, second.bond_b);
    }

    #[test]
    fn bonds_are_symmetric_and_break() {
        let mut world = World::new(test_config());
        world.add_bond(0, 1);
        assert_eq!(world.particles[0].bond_count, 1);
        assert!(world.bonded(0, 1));
        assert!(world.bonded(1, 0));

        let mut snapshot = Snapshot::new(world.field_side());
        world.snapshot_into(&mut snapshot);
        assert_eq!(snapshot.bond_a.len(), 1);
        assert_eq!(snapshot.bond_b.len(), 1);
        assert_eq!(snapshot.stats.bonds, 1);

        world.break_bond(0, 1);
        assert_eq!(world.particles[0].bond_count, 0);
        assert_eq!(world.particles[1].bond_count, 0);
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
