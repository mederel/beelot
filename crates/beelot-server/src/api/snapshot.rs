//! The player's view of a table now lives in `beelot-view`, shared with the apps; this module re-exports it so the
//! server's routes keep their paths.

pub use beelot_view::*;
