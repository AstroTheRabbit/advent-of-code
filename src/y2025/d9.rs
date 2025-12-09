use std::ops::{RangeInclusive, Sub};

use crate::include_input;

const INPUT: &str = include_input!("2025", "9");

#[derive(Debug, Clone, Copy)]
struct Pos {
    pub x: u64,
    pub y: u64,
}

impl Pos {
    #[inline]
    pub const fn new(x: u64, y: u64) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn min(a: Self, b: Self) -> Self {
        let x = u64::min(a.x, b.x);
        let y = u64::min(a.y, b.y);
        return Self::new(x, y);
    }

    #[inline]
    pub fn max(a: Self, b: Self) -> Self {
        let x = u64::max(a.x, b.x);
        let y = u64::max(a.y, b.y);
        return Self::new(x, y);
    }

    #[inline]
    pub fn area(a: Self, b: Self) -> u64 {
        let d = Self::max(a, b) - Self::min(a, b);
        return (d.x + 1) * (d.y + 1);
    }
}

impl Sub for Pos {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        return Self::new(self.x - rhs.x, self.y - rhs.y);
    }
}

#[derive(Debug)]
struct Edge {
    x: u64,
    y: RangeInclusive<u64>,
}

impl Edge {
    #[inline]
    pub fn new(a: Pos, b: Pos) -> Option<Self> {
        assert!((a.x == b.x) ^ (a.y == b.y), "Positions do not lie on one of the axes!");
        if a.x == b.x {
            return None;
        } else {
            let min_y = u64::min(a.y, b.y);
            let max_y = u64::max(a.y, b.y);
            return Some(Self { x: a.x, y: min_y..=max_y });
        }
    }

    #[inline]
    pub fn intersects(&self, p: &Pos) -> bool {
        return p.x == self.x && self.y.contains(&p.y);
    }
}

fn load_tiles() -> Vec<Pos> {
    let mut tiles = Vec::new();
    for l in INPUT.lines() {
        let (x, y) = l.split_once(',').unwrap();
        let pos = Pos::new(x.parse().unwrap(), y.parse().unwrap());
        tiles.push(pos);
    }
    return tiles;
}

pub fn solve_pt1() -> u64 {
    let tiles = load_tiles();

    let mut largest_area = 0;
    for i in 0..tiles.len() {
        for j in (i + 1)..tiles.len() {
            let a = tiles[i];
            let b = tiles[j];
            let area = Pos::area(a, b);
            if area > largest_area {
                largest_area = area;
            }
        }
    }
    return largest_area;
}

pub fn solve_pt2() -> u64 {
    unimplemented!("!TODO!");

	// let tiles = load_tiles();

    // // * Used for the "raymarch_edges" algorithm below.
    // // * Stores the vertical edges of the green-tiled area.
    // let mut edges = Vec::new();
    // for i in 0..tiles.len() {
    //     let j = (i + 1) % tiles.len();
    //     let a = tiles[i];
    //     let b = tiles[j];
    //     if let Some(edge) = Edge::new(a, b) {
    //         edges.push(edge);
    //     }
    // }

    // // * Returns `true` if the rectangle defined by `a` and `b` if fully within the green-tiled area.
    // fn raymarch_edges(edges: &[Edge], a: Pos, b: Pos) -> bool {
    //     let min = Pos::min(a, b);
    //     let max = Pos::max(a, b);

    //     for y in min.y..=max.y {
    //         let mut inside = false;
    //         for x in min.x..=max.x {
    //             if 
    //         }
    //     }
    // }

    // let mut largest_area = 0;
    // for i in 0..tiles.len() {
    //     for j in (i + 1)..tiles.len() {
    //         let a = tiles[i];
    //         let b = tiles[j];
    //         let area = Pos::area(a, b);
    //         if area > largest_area {
    //             for edge in &edges {

    //             }
    //             largest_area = area;
    //         }
    //     }
    // }
    // return largest_area;
}