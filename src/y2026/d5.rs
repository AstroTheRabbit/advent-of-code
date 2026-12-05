mod button;
mod digit;
mod value;

use std::collections::HashSet;
use crate::include_input;
use button::Button;
use value::Value;

const INPUT: &str = include_input!("2026", "5");

fn parse_buttons() -> Vec<Button> {
    INPUT.split_whitespace()
        .map(Button::parse)
        .collect()
}

pub fn solve_pt1() -> u32 {
    let buttons = parse_buttons();
    let mut results = HashSet::new();

    fn press_buttons<const N: usize>(results: &mut HashSet<u32>, buttons: [&Button; N]) {
        let mut value = Value::new();
        for button in buttons {
            value.apply(button);
        }
        let result = u32::from(&value);
        results.insert(result);
    }

    let l = buttons.len();

    for i in 0..l {
        press_buttons(&mut results, [&buttons[i]]);
        for j in 0..l {
            press_buttons(&mut results, [&buttons[i], &buttons[j]]);
            for k in 0..l {
                press_buttons(&mut results, [&buttons[i], &buttons[j], &buttons[k]]);
            }
        }
    }

    return results.into_iter().sum();
}

pub fn solve_pt2() -> u32 {
    const MAX_DIGITS: usize = 4;

    let buttons = parse_buttons();
    let mut results = HashSet::new();

    let mut stack = vec![Value::new()];

    while let Some(parent) = stack.pop() {
        for button in &buttons {
            let mut child = parent.clone();
            child.apply(button);

            if child.num_digits() <= MAX_DIGITS {
                let result = u32::from(&child);
                if results.insert(result) {
                    stack.push(child);
                }
            }
        }
    }

    return results.into_iter().sum();
}