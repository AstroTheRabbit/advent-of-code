use crate::include_input;

const INPUT: &str = include_input!("2026", "3");

fn parse_grid() -> Vec<Vec<bool>> {
    let mut grid = Vec::new();

    for l in INPUT.lines() {
        let mut row = Vec::with_capacity(l.len());

        for c in l.chars() {
            let t = match c {
                '#' => true,
                '.' => false,
                _ => panic!("Unexpected character '{}' in input!", c),
            };
            row.push(t);
        }

        grid.push(row);
    }

    return grid;
}

pub fn solve_pt1() -> u32 {
    let grid = parse_grid();

    let mut count = 0;

    let y_max = grid.len();
    // * Assuming every row is the same length.
    let x_max = grid[0].len();

    for y0 in 0..y_max {
        for y1 in (y0 + 1)..y_max {
            // * Side length of the square.
            let length = y1 - y0;

            for x0 in 0..(x_max - length) {
                let x1 = x0 + length;

                let tl = grid[y0][x0];
                let tr = grid[y0][x1];
                let bl = grid[y1][x0];
                let br = grid[y1][x1];

                if tl && tr && bl && br {
                    count += 1;
                }
            }
        }
    }

    return count;
}

pub fn solve_pt2() -> u32 {
    let grid = parse_grid();

    let mut count = 0;

    let y_max = grid.len();
    // * Assuming every row is the same length.
    let x_max = grid[0].len();

    for y1 in 0..y_max {
        for x1 in 0..x_max {
            for y0 in 0..y1 {
                for x0 in 0..=x1 {

                    // * Top-left-most corners.
                    if !grid[y0][x1] || !grid[y1][x0] {
                        continue;
                    }

                    let dy = x1 - x0;
                    let dx = y1 - y0;

                    let y2 = y0 + dy;
                    let x2 = x0 + dx;
                    let y3 = y1 + dy;
                    let x3 = x1 + dx;

                    // * Bounds check.
                    if y3 >= y_max || x3 >= x_max {
                        continue;
                    }

                    // * Bottom-right-most corners.
                    if !grid[y2][x3] || !grid[y3][x2] {
                        continue;
                    }

                    count += 1;
                }
            }
        }
    }

    return count;
}