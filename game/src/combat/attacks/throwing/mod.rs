//! Throwing what you hold. It is the weapon itself that flies, not a copy: the
//! hand is empty until the thrower goes to where it landed. The player throws at
//! the mouse, an enemy with a Thrower at where the player will be.
//!
//! In the order it happens: `throw` (with `aiming`), `flight`, `pick_up`.

pub mod aiming;
pub mod flight;
pub mod pick_up;
pub mod throw;
