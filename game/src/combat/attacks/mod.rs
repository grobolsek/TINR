//! The kinds of attacks, one file or folder each. An attack plays a clip of the
//! attacker's Animator, and what it does happens at the frames which that clip says.
//!
//! For a new one: its handler and systems go into `combat/plugin.rs`, its clip's name
//! into `ACTIONS` in `characters/animation.rs` (or running cuts it short).

pub mod melee;
pub mod throwing;
