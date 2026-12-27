mod eval;
mod help;
mod usage;

pub use eval::evaluate;
pub use help::help;
pub use usage::usage;

pub const MAX_MESSAGE_LENGTH: usize = 2000;
pub struct Data {
    pub client: reqwest::Client,
}
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
