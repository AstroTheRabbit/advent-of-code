use std::collections::VecDeque;
use super::digit::Digit;

// TODO: The example for the multiply button has a two-digit value,
// TODO: however my input is only single digits, so I'm not sure if this solution is truly general.

#[derive(Debug)]
pub enum Button {
    // * [A]
    Append(Digit),
    // * [*A]
    Multiply(Digit),
    // * [/A]
    Divide(Digit),
    // * [A->B]
    Replace(Digit, Digit),
    // * [oct]
    Octal,
    // * [bksp]
    Backspace,
}

impl Button {
    pub fn parse(button: &str) -> Self {
        let mut chars: VecDeque<char> = button.chars().collect();

        assert_eq!(chars.pop_front(), Some('['), "Button string must start with an opening square bracket");
        assert_eq!(chars.pop_back(), Some(']'), "Button string must end with a closing square bracket");

        let button = match chars.front() {
            Some('*') => Self::parse_multiply(&mut chars),
            Some('/') => Self::parse_divide(&mut chars),
            Some('o') => Self::parse_octal(&mut chars),
            Some('b') => Self::parse_backspace(&mut chars),
            Some(_) => Self::parse_append_replace(&mut chars),
            None => panic!("Invalid button string"),
        };

        assert_eq!(chars.pop_front(), None, "Unused characters in button string");
        return button;
    }

    fn parse_multiply(chars: &mut VecDeque<char>) -> Self {
        assert_eq!(chars.pop_front(), Some('*'), "Multiply string must start with an asterisk");

        let a = Self::try_pop_digit(chars).expect("Missing digit for multiply string");
        return Self::Multiply(a);
    }

    fn parse_divide(chars: &mut VecDeque<char>) -> Self {
        assert_eq!(chars.pop_front(), Some('/'), "Divide string must start with a forward slash");

        let a = Self::try_pop_digit(chars).expect("Missing digit for divide string");
        return Self::Divide(a);
    }

    fn parse_octal(chars: &mut VecDeque<char>) -> Self {
        for (i, c) in "oct".char_indices() {
            assert_eq!(chars.pop_front(), Some(c), "Octal string must have character '{}' at index {}", c, i)
        }
        return Self::Octal;
    }

    fn parse_backspace(chars: &mut VecDeque<char>) -> Self {
        for (i, c) in "bksp".char_indices() {
            assert_eq!(chars.pop_front(), Some(c), "Backspace string must have character '{}' at index {}", c, i)
        }
        return Self::Backspace;
    }

    fn parse_append_replace(chars: &mut VecDeque<char>) -> Self {
        let a = Self::try_pop_digit(chars).expect("Missing digit for append/replace string");

        match [chars.pop_front(), chars.pop_front()] {
            [Some('-'), Some('>')] => {
                let b = Self::try_pop_digit(chars).expect("Missing digit for replace string");
                Self::Replace(a, b)
            },
            [None, _] => Self::Append(a),
            [Some(c), _] => panic!("Unexpected character '{}' in append/replace string", c),
        }
    }

    fn try_pop_digit(chars: &mut VecDeque<char>) -> Option<Digit> {
        chars.pop_front().map(Digit::from)
    }
}