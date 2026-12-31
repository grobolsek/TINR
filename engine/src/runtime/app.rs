//! The App owns the World and runs the phases.

use bevy_ecs::prelude::*;
use bevy_ecs::relationship::Relationship;
use bevy_ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy_ecs::system::ScheduleSystem;
use serde::de::DeserializeOwned;

use crate::assets::server::Assets;
use crate::data::registry::Registry;
use crate::data::settings::{self, SettingsFiles};
use crate::events::bus::EventBus;
use crate::input::raw::RawInput;
use crate::runtime::determinism::{Rng, SeqCounter};
use crate::runtime::log::Log;
use crate::runtime::state::{AppState, apply_state_transition};
use crate::runtime::time::Time;
use crate::scene::prefab::Prefabs;

/// One schedule per phase of the frame. A system belongs to exactly one phase.
pub mod phase {
    use bevy_ecs::schedule::ScheduleLabel;

    /// Once, before the first frame: load the level.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Startup;
    /// Every frame, first: read input.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct First;
    /// Every tick: what does everyone want? (input, AI)
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Decide;
    /// Every tick: move things.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Simulate;
    /// Every tick: find and resolve contacts.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Collide;
    /// Every tick: timers, effects, rules.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Gameplay;
    /// Every tick, last: rebuild derived data. Called "Sync" in the design;
    /// renamed because `Sync` is a standard Rust trait.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct SyncPhase;
    /// Every frame: animation, camera, UI.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Update;
    /// Every frame: draw.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Render;
    /// Every frame, last: audio.
    #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Last;
}

/// A unit that adds its resources and systems in one place:
/// `app.add_plugin(TransformPlugin)`.
pub trait Plugin {
    fn build(&self, app: &mut App);
}

pub struct App {
    pub world: World,
    /// Real time not yet simulated, in seconds.
    accumulator: f64,
    /// At most this many ticks per frame; a slower machine drops time instead.
    pub max_ticks_per_frame: u32,
    started: bool,
}

impl App {
    pub fn new(fixed_hz: u32) -> Self {
        Self::with_seed(fixed_hz, 1)
    }

    pub fn with_seed(fixed_hz: u32, seed: u64) -> Self {
        let mut world = World::new();
        world.insert_resource(Time::new(fixed_hz));
        world.insert_resource(Rng::new(seed));
        world.init_resource::<SeqCounter>();
        world.init_resource::<AppState>();
        world.init_resource::<RawInput>();
        world.init_resource::<Log>();
        world.init_resource::<EventBus>();
        world.init_resource::<Registry>();
        world.init_resource::<SettingsFiles>();
        world.init_resource::<Assets>();
        world.init_resource::<Prefabs>();

        add_phase(&mut world, phase::Startup);
        add_phase(&mut world, phase::First);
        add_phase(&mut world, phase::Decide);
        add_phase(&mut world, phase::Simulate);
        add_phase(&mut world, phase::Collide);
        add_phase(&mut world, phase::Gameplay);
        add_phase(&mut world, phase::SyncPhase);
        add_phase(&mut world, phase::Update);
        add_phase(&mut world, phase::Render);
        add_phase(&mut world, phase::Last);

        Self { world, accumulator: 0.0, max_ticks_per_frame: 5, started: false }
    }

    /// `app.add_systems(phase::Simulate, integrate)`, or several: `(a, b).chain()`.
    /// Also works for OnEnter / OnExit schedules, which are created on first use.
    pub fn add_systems<M>(
        &mut self,
        phase: impl ScheduleLabel,
        systems: impl IntoScheduleConfigs<ScheduleSystem, M>,
    ) -> &mut Self {
        self.world.resource_mut::<Schedules>().add_systems(phase, systems);
        self
    }

    /// One rendered frame: 0 to 5 fixed ticks, then the per-frame phases. Returns how many ticks ran.
    pub fn frame(&mut self, real_dt: f64) -> u32 {
        self.startup();

        let real_dt = real_dt.min(0.25);

        let (fixed_dt, paused, scale) = {
            let mut t = self.world.resource_mut::<Time>();
            t.frame += 1;
            t.real_dt = real_dt;
            (t.fixed_dt, t.paused, t.scale)
        };

        self.world.run_schedule(phase::First);

        if !paused {
            self.accumulator += real_dt * scale;
        }

        let mut ticks = 0;

        while self.accumulator >= fixed_dt - 1e-9 && ticks < self.max_ticks_per_frame {
            self.tick();
            self.accumulator -= fixed_dt;
            ticks += 1;
        }
        if ticks == self.max_ticks_per_frame && self.accumulator > fixed_dt {
            self.accumulator = 0.0; // too slow: drop time instead of spiralling
        }
        self.world.resource_mut::<Time>().alpha = (self.accumulator / fixed_dt).clamp(0.0, 1.0);

        self.world.run_schedule(phase::Update);
        self.world.run_schedule(phase::Render);
        self.world.run_schedule(phase::Last);
        apply_state_transition(&mut self.world);
        ticks
    }

    /// One fixed step of the simulation: advance time, then run the tick phases in order.
    pub fn tick(&mut self) {
        let tick = {
            let mut time = self.world.resource_mut::<Time>();
            time.advance_tick();
            time.tick
        };
        self.world.resource_mut::<Log>().tick = tick;
        self.world.run_schedule(phase::Decide);
        self.world.run_schedule(phase::Simulate);
        self.world.run_schedule(phase::Collide);
        self.world.run_schedule(phase::Gameplay);
        self.world.run_schedule(phase::SyncPhase);
        apply_state_transition(&mut self.world);
    }

    /// Data files can now name this component: `app.register_component::<Velocity>("Velocity")`.
    pub fn register_component<T: Component + Clone + DeserializeOwned>(
        &mut self,
        name: &str,
    ) -> &mut Self {
        self.world.resource_mut::<Registry>().component::<T>(name);
        self
    }

    /// Data files can now name this relationship: `app.register_relation::<OwnedBy>("OwnedBy")`.
    pub fn register_relation<R: Relationship>(&mut self, name: &str) -> &mut Self {
        self.world.resource_mut::<Registry>().relation::<R>(name);
        self
    }

    /// The resource `T` is read from a data file, `rules.yaml` here, before the level is
    /// loaded and again when the file changes: `app.register_settings::<Rules>("rules")`.
    pub fn register_settings<T: Resource + DeserializeOwned>(&mut self, path: &str) -> &mut Self {
        settings::register::<T>(self, path, None);
        self
    }

    /// The same, but what is in the file `user` counts more than what is in `path`. That
    /// file has only the settings that are different, and does not have to be there.
    pub fn register_user_settings<T: Resource + DeserializeOwned>(
        &mut self,
        path: &str,
        user: &str,
    ) -> &mut Self {
        settings::register::<T>(self, path, Some(user));
        self
    }

    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        plugin.build(self);
        self
    }

    /// Runs Startup phase, once
    pub fn startup(&mut self) {
        if !self.started {
            self.world.run_schedule(phase::Startup);
            self.started = true;
        }
    }
}

/// Creates an empty phase. The single-threaded executor runs systems one after
/// another in a fixed order, which keeps every run identical.
fn add_phase(world: &mut World, label: impl ScheduleLabel) {
    let mut schedule = Schedule::new(label);
    schedule.set_executor(SingleThreadedExecutor::new());
    world.add_schedule(schedule);
}
