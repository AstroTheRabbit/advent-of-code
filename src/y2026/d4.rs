use crate::include_input;

const INPUT: &str = include_input!("2026", "4");

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl Color {
    pub fn parse(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Unknown,
            _ => panic!("Unexpected character '{}' in input!", c),
        }
    }
}

fn find_best_len(barcode: &[Color], seq: &mut Vec<Color>) -> usize {
    let barcode_len = barcode.len();
    let mut best_len = barcode_len;

    's: for seq_len in 1..barcode_len {
        barcode[..seq_len].clone_into(seq);

        for i in 0..barcode_len {
            let si = i % seq_len;
            let bc = barcode[i];
            let sc = seq[si];

            match (bc, sc) {
                (Color::Unknown, _) => {
                    // * The barcode color is unknown, so it can be filled in with any color :).
                },
                (_, Color::Unknown) => {
                    // * The barcode color is known, but the sequence color is currently unknown,
                    // * so we need to fill in this sequence color with this barcode color.
                    seq[si] = barcode[i];
                },
                (_, _) => match bc == sc {
                    true => {
                        // * The barcode color and sequence color are the same :).
                    },
                    false => {
                        // * The barcode color and the sequence color aren't the same :(.
                        continue 's;
                    },
                },
            }
        }

        best_len = seq_len;
        break 's;
    }

    return best_len;
}

pub fn solve_pt1() -> usize {
    let barcodes = INPUT
        .lines()
        .map(str::chars)
        .map(|bc| bc.map(Color::parse))
        .map(|bc| bc.collect::<Vec<_>>());

    let mut seq = Vec::new();

    return barcodes
        .map(|bc| find_best_len(&bc, &mut seq))
        .sum();
}

pub fn solve_pt2() -> usize {
    let barcode: Vec<Color> = INPUT
        .lines()
        .flat_map(str::chars)
        .map(Color::parse)
        .collect();

    let mut seq = Vec::new();

    return find_best_len(&barcode, &mut seq);
}