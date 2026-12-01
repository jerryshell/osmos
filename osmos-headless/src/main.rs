use osmos_sim::{SimConfig, World};

fn main() {
    let mut seed = 42_u64;
    let mut particles = SimConfig::default().particles;
    let mut max_particles = 4096_usize;
    let mut field_side = SimConfig::default().field_side;
    let mut ticks = 3600_u64;
    let mut report = 300_u64;

    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--seed" => seed = parse(&mut arguments, "seed"),
            "--particles" => particles = parse(&mut arguments, "particles"),
            "--max-particles" => max_particles = parse(&mut arguments, "max particles"),
            "--field" => field_side = parse(&mut arguments, "field side"),
            "--ticks" => ticks = parse(&mut arguments, "ticks"),
            "--report" => report = parse(&mut arguments, "report interval"),
            other => panic!("unknown argument: {other}"),
        }
    }

    let config = SimConfig {
        seed,
        particles,
        max_particles: max_particles.max(particles),
        field_side,
        ..SimConfig::default()
    };

    let mut world = World::new(config);
    println!(
        "tick,population,births,deaths,bonds,kills,bites,mean_turn,chase,flee,mean_energy,mean_age,field_energy,particle_energy"
    );

    let mut next_report = 0;
    while world.tick() < ticks {
        if world.tick() >= next_report {
            let stats = world.stats();
            println!(
                "{},{},{},{},{},{},{},{:.4},{:.3},{:.3},{:.4},{:.1},{:.1},{:.1}",
                stats.tick,
                stats.population,
                stats.births,
                stats.deaths,
                stats.bonds,
                stats.kills,
                stats.bites,
                stats.mean_turn,
                stats.chase_rate,
                stats.flee_rate,
                stats.mean_energy,
                stats.mean_age,
                stats.field_energy,
                stats.particle_energy
            );
            next_report += report.max(1);
        }
        world.step();
    }

    let stats = world.stats();
    println!(
        "# done ticks={} population={} births={} deaths={} field={:.1} particles={:.1} dissipated={:.1}",
        stats.tick,
        stats.population,
        stats.births,
        stats.deaths,
        stats.field_energy,
        stats.particle_energy,
        world.dissipated()
    );
}

fn parse<T: std::str::FromStr>(arguments: &mut impl Iterator<Item = String>, name: &str) -> T {
    let value = arguments
        .next()
        .unwrap_or_else(|| panic!("missing value for {name}"));
    value
        .parse()
        .unwrap_or_else(|_| panic!("invalid value for {name}: {value}"))
}
