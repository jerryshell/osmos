pub mod genome;
pub mod math;
pub mod rng;

pub use genome::{Genome, HIDDEN, INPUTS, OUTPUTS, PARAMS};
pub use math::{wrap_delta, wrap_position, Vec2};
pub use rng::Rng;
