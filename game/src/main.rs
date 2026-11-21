use tinr_engine::prelude::*;
use tinr_game::GamePlugin;
use tinr_platform::{Config, run};

fn main() {
    let config = Config { title: tinr_engine::NAME.to_string(), ..Default::default() };
    run(config, |app| {
        app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    });
}
