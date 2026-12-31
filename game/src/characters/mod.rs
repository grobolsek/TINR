//! What the player and the enemies share: how they run, jump, turn and look doing it.
//! None of it knows who decides where to go: that is an Intent, filled by the keys or
//! by `ai`.

pub mod animation;
pub mod dash;
pub mod enemy;
pub mod facing;
pub mod player;
pub mod plugin;
pub mod runner;
