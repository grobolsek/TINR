//! A*: the cheapest way through a graph.
//!
//! It always goes on from the place that looks best: what the way there has cost,
//! plus a guess of what is still missing to the goal. Without the guess it would
//! search in all directions alike (Dijkstra); with it, towards the goal first.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// The cheapest way from `start` to `goal`, both included. None if there is none, or
/// if it would cost more than `longest`: then it is not worth it.
/// `next`: where one gets from a node in one step, and what each step costs.
/// `guess`: about how much is missing from a node to the goal. The way is only sure
/// to be the cheapest if that is never more than it really costs.
pub fn a_star<N: Copy + Ord>(
    start: N,
    goal: N,
    longest: u32,
    next: impl Fn(N) -> Vec<(N, u32)>,
    guess: impl Fn(N) -> u32,
) -> Option<Vec<N>> {
    // What is known: the cheapest way to each node so far, and the node before it.
    let mut cost = BTreeMap::from([(start, 0)]);
    let mut came_from: BTreeMap<N, N> = BTreeMap::new();
    // What to look at next. A BinaryHeap gives the biggest first; Reverse turns
    // that round: the smallest cost + guess first.
    let mut open = BinaryHeap::from([Reverse((guess(start), start))]);

    while let Some(Reverse((estimate, node))) = open.pop() {
        if node == goal {
            return Some(way_to(goal, &came_from));
        }
        if estimate > cost[&node] + guess(node) {
            continue; // an old entry: a cheaper way to it was found since
        }
        for (to, step) in next(node) {
            let new_cost = cost[&node] + step;
            let estimate = new_cost + guess(to);
            if estimate <= longest && cost.get(&to).is_none_or(|old| new_cost < *old) {
                cost.insert(to, new_cost);
                came_from.insert(to, node);
                open.push(Reverse((estimate, to)));
            }
        }
    }
    None
}

/// Backwards from `node` to the start, and turned round.
fn way_to<N: Copy + Ord>(node: N, came_from: &BTreeMap<N, N>) -> Vec<N> {
    let mut way = vec![node];
    while let Some(before) = came_from.get(way.last().unwrap()) {
        way.push(*before);
    }
    way.reverse();
    way
}
