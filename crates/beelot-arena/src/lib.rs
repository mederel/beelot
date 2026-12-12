//! The bot arena: plays two arena bots against each other on seeded duplicate deals and reports
//! how they did, fits the bots' all trumps and no trumps estimates, and replays the debug file of a game (US-262).

pub mod arena;
pub mod bid_data;
pub mod bid_train;
pub mod differenzler;
pub mod fit;
pub mod replay;
pub mod report;
pub mod report_format;

pub use arena::{BotArena, Dealing};
pub use report::{ArenaReport, Rate, Timing};
