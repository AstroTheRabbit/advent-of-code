use crate::include_input;
use std::collections::HashMap;

const INPUT: &str = include_input!("2026", "1");

fn parse_counts() -> HashMap<u32, u32> {
    let mut counts = HashMap::new();

    for l in INPUT.lines() {
        let id = l.parse::<u32>().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    return counts;
}

pub fn solve_pt1() -> u32 {
    let counts = parse_counts();

    let mut sorted = counts.keys().collect::<Vec<_>>();
    sorted.sort_by_key(|id| counts[id]);
    sorted.reverse();

    let a = sorted[0];
    let b = sorted[1];
    let c = sorted[2];

    return a * b * c;
}

pub fn solve_pt2() -> u32 {
    let counts = parse_counts();

    let mut sorted = counts.keys().collect::<Vec<_>>();
    sorted.sort_by_key(|id| counts[id]);

    let a = sorted[0];
    let b = sorted[1];
    let c = sorted[2];

    return a * b * c;
}