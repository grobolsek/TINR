//! Finding the way over the whole level, with A* (enemies/hunter).
//!
//! The level is turned into a graph once (`way_map`). Its nodes are spots to stand on,
//! its edges are moves from one spot to another: walking, dropping off an edge,
//! jumping. Every move was tried in a small simulation that takes the same steps as
//! a tick of the game (`mover`), so whoever follows a way through the graph really gets
//! there. Someone with a Pathfinder looks for the quickest way with A* and follows it
//! (`follow`).

pub mod follow;
pub mod mover;
pub mod way_map;
