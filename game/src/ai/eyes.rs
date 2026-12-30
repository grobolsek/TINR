//! What an enemy sees: walls, ground, and whether something is in between.

use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::ray::{RayHit, first_solid};
use tinr_engine::prelude::*;

use crate::constants::Constants;

/// What an enemy looks at to find its way.
pub(super) type Solid = (&'static Collider, &'static Body, &'static GlobalTransform);

/// An enemy's eyes: where it is, half its size, and the solid things around it
/// that never move.
pub(super) struct Eyes<'a> {
    pub(super) at: Vec2,
    pub(super) half: Vec2,
    pub(super) solids: Vec<(&'a Collider, &'a Body, &'a GlobalTransform)>,
    pub(super) constants: &'a Constants,
}

impl<'a> Eyes<'a> {
    /// `reach`: how far around `at` it looks. What is there is collected once, so
    /// that every look after that has little to go through.
    pub(super) fn new(
        at: Vec2,
        half: Vec2,
        reach: Vec2,
        constants: &'a Constants,
        all: impl Iterator<Item = (&'a Collider, &'a Body, &'a GlobalTransform)>,
    ) -> Self {
        let area = Aabb { min: at - reach, max: at + reach };
        let is_near = |(c, body, t): &(&Collider, &Body, &GlobalTransform)| {
            body.is_static
                && !c.sensor
                && Aabb::of(&c.shape.place(t)).is_none_or(|b| b.overlaps(&area))
        };
        Self { at, half, solids: all.filter(is_near).collect(), constants }
    }

    /// The first solid on the straight line from one point to another.
    pub(super) fn look(&self, from: Vec2, to: Vec2) -> Option<RayHit> {
        first_solid(self.solids.iter().copied(), from, to)
    }

    /// Whether nothing solid is on the way along these points.
    pub(super) fn are_free(&self, points: &[Vec2]) -> bool {
        points.windows(2).all(|p| self.look(p[0], p[1]).is_none())
    }

    /// Whether there is ground to step on `far` ahead of its middle.
    pub(super) fn ground_ahead(&self, dir: f32, far: f32) -> bool {
        let ahead = self.at + Vec2::new(dir * far, 0.0);
        let down = Vec2::new(0.0, self.half.y + self.constants.ai.ground_below);
        self.look(ahead, ahead + down).is_some()
    }

    /// Whether something is in its way: at its feet (a step) or at its head (a
    /// low ceiling).
    pub(super) fn wall_ahead(&self, dir: f32) -> bool {
        let numbers = &self.constants.ai;
        let ahead = Vec2::new(dir * (self.half.x + numbers.wall_ahead), 0.0);
        [self.half.y - numbers.same_height, -self.half.y + numbers.head_room].into_iter().any(|y| {
            let from = self.at + Vec2::new(0.0, y);
            self.look(from, from + ahead).is_some()
        })
    }
}
