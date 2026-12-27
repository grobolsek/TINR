use tinr_engine::prelude::*;
use tinr_game::{GamePlugin, StartLevel};
use tinr_platform::{Config, run};

fn main() {
    let config = Config { title: tinr_engine::NAME.to_string(), ..Default::default() };
    run(config, |app| {
        app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
        app.world.insert_resource(StartLevel(level_name()));
    });
}

/// The level to play: `--level room` is levels/room.yaml. Default: ruins.
fn level_name() -> String {
    let args: Vec<String> = std::env::args().collect();
    let at = args.iter().position(|a| a == "--level");
    at.and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| "ruins".into())
}
