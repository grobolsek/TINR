//! CombatPlugin: hands, weapons and health, and every kind of attack.

use tinr_engine::graphics::animation::animate;
use tinr_engine::prelude::*;
use tinr_engine::scene::transform::integrate;

use super::attacks::melee::{start_attack, weapon_hits};
use super::attacks::throwing::flight::{thrown_hits, turn_thrown};
use super::attacks::throwing::throw::{Thrower, release, start_throw};
use super::hand::{Hand, hand_from_frame, hold_weapon};
use super::health::{Health, Iframes, count_down_iframes};
use super::weapon::Weapon;
use crate::characters::facing::turn_to_intent;
use crate::characters::runner::move_runner;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Hand>("Hand");
        app.register_component::<Weapon>("Weapon");
        app.register_component::<Health>("Health");
        app.register_component::<Iframes>("Iframes");
        app.register_component::<Thrower>("Thrower");
        app.add_systems(
            phase::Decide,
            (
                hand_from_frame.after(animate),
                hold_weapon.after(turn_to_intent).after(hand_from_frame),
                // An enemy aims at where the player is going. Before move_runner changes
                // that, so that it is what `think` has decided with.
                release.after(hold_weapon).before(move_runner),
            ),
        );
        app.add_systems(phase::Simulate, turn_thrown.after(integrate));
        app.add_systems(phase::Gameplay, (count_down_iframes, weapon_hits, thrown_hits).chain());

        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("Input.attack", start_attack);
        bus.observe("Input.throw", start_throw);
    }
}
