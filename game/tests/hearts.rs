//! The player's hearts, top-right.

use tinr_engine::graphics::atlas::atlas;
use tinr_engine::prelude::*;
use tinr_game::combat::health::damage;
use tinr_game::prelude::*;

/// The test room, after one frame.
fn play() -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.frame(1.0 / 60.0);
    app
}

fn player(app: &mut App) -> Entity {
    app.world.query_filtered::<Entity, With<Player>>().single(&app.world).unwrap()
}

/// What the hearts show after the next frame: "#+-" is a full one, a half and an empty one.
fn hearts(app: &mut App) -> String {
    app.frame(1.0 / 60.0);
    let sign = |icon: &Icon| match icon.region.as_str() {
        "heart" => '#',
        "heart_half" => '+',
        "heart_empty" => '-',
        other => panic!("what is {other}?"),
    };
    app.world.resource::<Hud>().icons.iter().map(sign).collect()
}

#[test]
fn a_hit_empties_a_heart_and_a_restart_fills_them() {
    let mut app = play();
    assert_eq!(hearts(&mut app), "###");
    let player = player(&mut app);
    app.world.entity_mut(player).remove::<Iframes>(); // three hits in a row all count
    for left in ["##-", "#--", "---"] {
        damage(&mut app.world, player, player, 1.0);
        assert_eq!(hearts(&mut app), left);
    }
    assert_eq!(hearts(&mut app), "---", "they stay when the player is gone");

    app.world.resource_mut::<RawInput>().pressed.insert("r".into());
    assert_eq!(hearts(&mut app), "###");
}

#[test]
fn there_is_a_heart_for_every_hp_and_half_a_heart_for_a_part_of_one() {
    let mut app = play();
    let player = player(&mut app);
    *app.world.get_mut::<Health>(player).unwrap() = Health { hp: 1.5, max: 5.0 };
    assert_eq!(hearts(&mut app), "#+---");
}

#[test]
fn the_atlas_has_the_pictures_of_the_hearts() {
    let mut app = play();
    let player = player(&mut app);
    damage(&mut app.world, player, player, 1.5);
    assert_eq!(hearts(&mut app), "#+-", "all three pictures are shown");
    for icon in app.world.resource::<Hud>().icons.clone() {
        let atlas = atlas(&mut app.world, &icon.atlas).unwrap();
        assert!(atlas.regions.contains_key(&icon.region), "no {}", icon.region);
    }
}
