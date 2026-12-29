//! Enemy AI. It only decides: it fills the Intent (which way to go), asks the
//! Runner for a jump and starts the attack. Moving, jumping, turning, animating
//! and hurting are the same code as for the player.
//!
//! Every enemy has a Brain, a state machine: it is always in one Mode.
//!
//! Idle -> sees the player -> Chase -> close enough -> WindUp -> attacks -> Rest -> ...
//!
//! What makes the kinds of enemies different are the parts they have besides it:
//! - none (enemies/red): goes straight at the player, and jumps where a single jump
//!   gets it on (Chase <-> Jump; `direct`),
//! - a Pathfinder (enemies/hunter): takes the quickest way over the whole level, with
//!   as many jumps as it takes, found with A* (`pathfinding`),
//! - a Thrower (enemies/thrower): throws its weapon at where the player is going to be
//!   (`combat/attacks/throwing`), and then has to get it back (Fetch).

pub mod brain;
pub mod direct;
pub mod eyes;
pub mod pathfinding;
pub mod plugin;
pub mod think;
