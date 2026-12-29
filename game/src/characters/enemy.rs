//! The mark on every enemy.

use serde::Deserialize;
use tinr_engine::prelude::*;

/// An enemy. A marker: what it does is in its Brain.
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct Enemy;
