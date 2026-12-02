use crate::include_input;

const INPUT: &str = include_input!("2026", "2");

#[derive(Debug, Copy, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const LENGTH: usize = 6;

    pub fn parse(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Unexpected character '{}' in input!", c),
        }
    }

    pub fn to_index(self) -> usize {
        match self {
            Self::Red    => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green  => 3,
            Self::Blue   => 4,
            Self::Violet => 5,
        }
    }

    pub fn dist_to(self, next: Self) -> usize {
        let si = self.to_index();
        let ni = next.to_index();

        if ni > si {
            ni - si
        } else {
            (Self::LENGTH - si) + ni
        }
    }

    pub fn prev_color(self) -> Self {
        match self {
            Self::Red    => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green  => Self::Yellow,
            Self::Blue   => Self::Green,
            Self::Violet => Self::Blue,
        }
    }
}

fn parse_program() -> Vec<Color> {
    INPUT.chars().map(Color::parse).collect()
}

pub fn solve_pt1() -> usize {
    let program = parse_program();

    let mut steps = 0;
    let mut current = Color::Red;

    for next in program {
        steps += current.dist_to(next);
        current = next;
    }

    return steps;
}

pub fn solve_pt2() -> usize {
    let program = parse_program();
    let program_len = program.len();

    let mut counts = [0usize; Color::LENGTH];
    for color in &program {
        let i = color.to_index();
        counts[i] += 1;
    }

    let mut current = Color::Red;
    let mut steps = 0;

    for _ in 0..program_len {
        let mut next = current;
        for _ in 0..Color::LENGTH {
            let i = next.to_index();
            if counts[i] > 0 {
                counts[i] -= 1;
                break;
            } else {
                next = next.prev_color();
            }
        }

        steps += current.dist_to(next);
        current = next;
    }

    return steps;
}