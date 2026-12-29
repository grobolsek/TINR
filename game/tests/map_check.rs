//! The map checker (`cargo check-map`), on levels so small that it is clear what
//! it has to say. One art pixel, the unit of `size`, is 4 units.

use tinr_game::level::map_check::{Report, check_map};

/// A room from x = -200 to 200 between two high walls, with these pieces in it.
/// The player starts on the left.
fn check(pieces: &str) -> Report {
    check_from("[-120, -40]", pieces)
}

fn check_from(start: &str, pieces: &str) -> Report {
    let level = format!(
        "spawns:
  - {{prefab: camera, components: {{Camera: {{bounds: [-200, -300, 200, 400]}}}}}}
  - {{prefab: ruins/unseen, at: [-220, 0], size: [10, 250]}}
  - {{prefab: ruins/unseen, at: [220, 0], size: [10, 250]}}
  - {{prefab: player, at: {start}}}
{pieces}"
    );
    check_map("test", &[("levels/test", &level)]).unwrap()
}

/// Ground over the whole width, its top at y = 0.
const GROUND: &str = "  - {prefab: ruins/unseen, at: [0, 200], size: [100, 100]}\n";

#[test]
fn a_room_with_a_step_that_can_be_jumped_is_fine() {
    let report = check(&format!("{GROUND}  - {{prefab: ruins/block_mossy, at: [80, -36]}}\n"));
    assert!(report.is_ok(), "{report}");
    assert!(report.places > 15 && report.hard.is_empty(), "{report}");
}

#[test]
fn a_pit_too_deep_to_get_out_of_is_a_trap() {
    let report = check(
        "  - {prefab: ruins/unseen, at: [-100, 200], size: [50, 100]}
  - {prefab: ruins/unseen, at: [100, 350], size: [50, 25]}\n", // its top is 300 lower
    );
    let trap = "stone at [100, 350]: no way back to the start. \
                One gets there from the stone at [-100, 200]";
    assert_eq!(report.traps, [trap]);
    assert!(!report.is_ok());
}

#[test]
fn a_ledge_that_is_too_high_is_reported_with_its_position() {
    let report = check(&format!("{GROUND}  - {{prefab: ruins/ledge, at: [60, -200]}}\n"));
    assert_eq!(report.unreached, ["gets onto the ledge at [60, -200]"]);
}

#[test]
fn a_hole_in_the_floor_is_a_way_out_of_the_map() {
    let report = check("  - {prefab: ruins/unseen, at: [-100, 200], size: [50, 100]}\n");
    assert_eq!(report.falls, ["off the stone at [-100, 200], out of the map"]);
}

#[test]
fn a_gap_narrower_than_the_player_is_a_crack() {
    // The player starts on a cliff. Beside it is a shaft, 34 wide (the player is 32),
    // and at its end a ledge that leaves only 30, so low over the ground that there
    // is no room to stand under it.
    let level = |ledge_x: i32| {
        format!(
            "{GROUND}  - {{prefab: ruins/unseen, at: [-20, -82], size: [20, 41]}}
  - {{prefab: ruins/unseen, at: [94, -200], size: [20, 50]}}
  - {{prefab: ruins/unseen, at: [{ledge_x}, -70], size: [22, 7]}}\n"
        )
    };
    let report = check_from("[-20, -200]", &level(94));
    assert_eq!(report.cracks.len(), 1, "{report}");
    let report = check_from("[-20, -200]", &level(64)); // right against the cliff
    assert!(report.cracks.is_empty(), "{report}");
}

#[test]
fn a_joint_trips_a_runner_unless_there_is_a_road_over_it() {
    let halves = "  - {prefab: ruins/unseen, at: [-100, 200], size: [50, 100]}
  - {prefab: ruins/unseen, at: [100, 200], size: [50, 100]}\n";
    assert!(!check(halves).trips.is_empty());
    let report =
        check(&format!("{halves}  - {{prefab: ruins/road, at: [0, 5], size: [100, 3]}}\n"));
    assert!(report.is_ok(), "{report}");
}

#[test]
fn a_level_that_is_not_there_says_so() {
    let error = check_map("nowhere", &[]).unwrap_err();
    assert!(error.contains("levels/nowhere.yaml"), "{error}");
}
