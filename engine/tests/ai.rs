//! A*, on maps drawn with letters: `S` start, `G` goal, `#` wall, `~` slow ground
//! (5 to step on, everything else costs 1).

use tinr_engine::ai::a_star::a_star;

type Cell = (i32, i32);

/// The way it finds, if one costs at most `longest`, and how many cells it looked at.
fn solve(map: &[&str], longest: u32) -> (Option<Vec<Cell>>, usize) {
    let at = |(x, y): Cell| {
        let row = usize::try_from(y).ok().and_then(|y| map.get(y))?;
        row.chars().nth(usize::try_from(x).ok()?)
    };
    let find = |wanted: char| {
        let cells = (0..map.len() as i32).flat_map(|y| (0..20).map(move |x| (x, y)));
        cells.into_iter().find(|c| at(*c) == Some(wanted)).unwrap()
    };
    let goal = find('G');
    let looked = std::cell::Cell::new(0);
    let way = a_star(
        find('S'),
        goal,
        longest,
        |(x, y)| {
            looked.set(looked.get() + 1);
            let around = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
            let price = |c: Cell| at(c).filter(|c| *c != '#').map(|c| if c == '~' { 5 } else { 1 });
            around.into_iter().filter_map(|c| Some((c, price(c)?))).collect()
        },
        |(x, y)| ((x - goal.0).abs() + (y - goal.1).abs()) as u32,
    );
    (way, looked.get())
}

#[test]
fn it_goes_round_a_wall_by_the_shortest_way() {
    let map = [
        ".....", //
        ".###.", //
        "S.#.G", //
        "..#..", //
        ".....", //
    ];
    let way = solve(&map, 100).0.unwrap();
    // Down and round is 8 steps (as is up and round): 9 cells with the start.
    assert_eq!(way.len(), 9);
    assert_eq!((way[0], way[8]), ((0, 2), (4, 2)));
}

#[test]
fn a_longer_way_that_costs_less_is_better() {
    let map = [
        ".....", //
        "S~~~G", //
    ];
    // Straight on costs 5 + 5 + 5 + 1 = 16; over the top 6 steps cost 6.
    let way = solve(&map, 100).0.unwrap();
    assert_eq!(way.len(), 7);
    assert!(way.contains(&(2, 0)));
}

#[test]
fn the_guess_keeps_it_from_looking_everywhere() {
    let field = [".".repeat(20), format!("..........S...G{}", ".".repeat(5)), ".".repeat(20)];
    let (way, looked) = solve(&field.each_ref().map(|r| r.as_str()), 100);
    assert_eq!(way.unwrap().len(), 5);
    assert!(looked < 12, "it looked at {looked} of 60 cells");
}

#[test]
fn there_is_not_always_a_way() {
    let map = [
        "S...#G", //
        "....#.", //
    ];
    assert_eq!(solve(&map, 100).0, None);
}

#[test]
fn a_way_that_is_too_long_is_not_worth_it() {
    let map = [
        "S#G", //
        ".#.", //
        "...", //
    ];
    assert_eq!(solve(&map, 6).0.map(|way| way.len()), Some(7), "6 steps");
    assert_eq!(solve(&map, 5).0, None);
}
