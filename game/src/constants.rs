//! The numbers of the rules, from data/constants/constants.yaml. Every one is required, so
//! the file is the only place where they are.

use serde::{Deserialize, Deserializer};
use tinr_engine::prelude::*;

/// All of them. A system asks for `Res<Constants>`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constants {
    pub world: WorldConstants,
    pub ai: AiConstants,
    pub pathfinding: PathfindingConstants,
    pub throwing: ThrowingConstants,
    pub map_check: MapCheckConstants,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldConstants {
    /// Pull down, in pixels per second².
    #[serde(deserialize_with = "above_zero")]
    pub gravity: f32,
    /// The fastest anything falls, in pixels per second.
    pub max_fall: f32,
}

/// How enemies without a Pathfinder walk and jump.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiConstants {
    /// How near its middle comes to an edge: it stops well before it...
    pub stop_before_edge: f32,
    /// ...but one that jumps goes right up to it, because from there it gets further.
    pub jump_before_edge: f32,
    /// Ground at most this much higher or lower is still the ground it is on.
    pub same_height: f32,

    /// It looks at least this far around it, in pixels, however short its sight is.
    pub look_around: f32,
    /// Ground this far below its feet is still ground to step on, in pixels.
    pub ground_below: f32,
    /// Something this near in front of it is in the way, in pixels...
    pub wall_ahead: f32,
    /// ...but not if it only touches this much of its head.
    pub head_room: f32,

    /// How much of its highest and its widest jump it counts on: a bit less than it can.
    pub jump_height_used: f32,
    pub jump_width_used: f32,
    /// Where it looks for a place to land, from and to, in halves of its width.
    pub first_spot: u32,
    pub last_spot: u32,
    /// It checks for room this far out from its middle; 1 is its edge.
    pub inside_edges: f32,

    /// This near to the side it is there, in widths of its body.
    pub arrived: f32,
    /// Down to something this near it walks, further it jumps, in widths of its body.
    pub walk_down: f32,
    /// It does not jump back to within this of where it came from, in widths of its body.
    pub turn_back: f32,
}

/// How a Pathfinder turns the level into a graph, and follows its way.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathfindingConstants {
    /// Spots on the same ground are at most this far apart, in pixels.
    #[serde(deserialize_with = "above_zero")]
    pub spacing: f32,
    /// How deep it drops at most, in pixels.
    pub drop: f32,
    /// Ground at most this much higher or lower is still the same ground, in pixels.
    pub same_height: f32,
    /// So far to the side of its spot can a jump begin, in pixels.
    pub take_off: f32,
    /// A move that takes longer than this is none, in seconds.
    pub longest_move: f32,
    /// A new way is looked for this often, in seconds: the goal moves.
    pub plan_every: f32,

    /// The first and last spot are this far from the edges of the ground, in pixels.
    pub edge: f32,
    /// It tries spots as far to the side as it runs in this time, in seconds: a jump does
    /// not last longer.
    pub jump_time: f32,
    /// So many spots of every other ground are tried on each side, the nearest ones.
    pub spots_tried: usize,
    /// A move has worked if it ends this near its spot, to the side and up or down...
    pub lands_within: Vec2,
    /// ...and has failed this far below it, in pixels.
    pub fallen_past: f32,

    /// Which spot is the nearest: up and down counts this many times as much as to the
    /// side.
    pub height_counts: f32,
    /// A spot that is too near to the goal counts as this many keep_offs further away.
    pub too_near: f32,
    /// How much it prefers the spots on its own side of the goal.
    pub this_side: f32,
    /// It walks on from the last spot if the goal is at most this many spacings away.
    pub last_bit: f32,

    /// This near to the side, a step of the way is done, in pixels.
    pub arrived: f32,
    /// Slower than this it counts as standing, and may jump, in pixels per second.
    pub stands_below: f32,
    /// It stops this many widths of its body beside the player.
    pub keep_off: f32,
}

/// Weapons that are thrown.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThrowingConstants {
    /// Throws that take longer than this are not considered, in seconds.
    pub longest_throw: f32,
    /// The points of a path are at most this far apart, in seconds.
    #[serde(deserialize_with = "above_zero")]
    pub path_step: f32,
    /// Half the height of the player.
    pub player_half: f32,
    /// How near its middle it can be picked up, in pixels. More than touching it: it can
    /// land in a gap too low to walk into.
    pub arm: f32,
    /// In the air this long (it fell out of the map), it goes back to its thrower. So
    /// it does when it lands where the thrower cannot get to it.
    pub lost_after: f32,
    /// An enemy that has not got to its weapon has it back after this long, in seconds.
    /// The player never does: it has to go there.
    pub give_up_after: f32,
    /// How fast it turns after it bounced off something, in radians per second.
    pub tumble: f32,

    /// How far below a player in the air it looks for the ground, in pixels.
    pub ground_within: f32,
    /// Off somebody it bounces back with this much of its speed...
    pub hit_back: f32,
    /// ...and up this fast, in pixels per second.
    pub hit_up: f32,
    /// Off a wall or a ceiling it keeps this much of the speed it had into it.
    pub wall_bounce: f32,
    /// Its tip goes this deep into the ground, in pixels at scale 1.
    pub sticks_in: f32,
    /// One that tumbled stands in the ground at this angle, in degrees.
    pub sticks_at: f32,
    /// One reaches for it this far above the ground, in pixels.
    pub reach_above: f32,
    /// It looks for room to stand near it in steps this long, in pixels.
    #[serde(deserialize_with = "above_zero")]
    pub room_step: f32,
}

/// `cargo check-map`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapCheckConstants {
    /// A piece only reached in fewer ways than this is reported as hard.
    pub comfortable: u32,
    /// Someone who has not come to rest after this many ticks is falling forever.
    pub falling: u32,
}

/// For what something is divided by: with 0 the game would stand still.
fn above_zero<'de, D: Deserializer<'de>>(data: D) -> Result<f32, D::Error> {
    let number = f32::deserialize(data)?;
    if number > 0.0 {
        return Ok(number);
    }
    Err(serde::de::Error::custom(format!("has to be above 0, got {number}")))
}

/// System (Startup, after LoadSettings), and handler for "DataReloaded": the engine pulls
/// everything down as strongly as the constants say.
pub fn set_gravity(world: &mut World) {
    let WorldConstants { gravity, max_fall } = world.resource::<Constants>().world;
    world.insert_resource(Gravity::down(gravity).with_max_fall(max_fall));
}
