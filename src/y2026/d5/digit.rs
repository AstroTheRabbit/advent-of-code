use std::ops::{Add, Div, Mul};

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum Digit {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}

impl From<char> for Digit {
    #[inline]
    fn from(value: char) -> Self {
        match value {
            '0' => Self::Zero,
            '1' => Self::One,
            '2' => Self::Two,
            '3' => Self::Three,
            '4' => Self::Four,
            '5' => Self::Five,
            '6' => Self::Six,
            '7' => Self::Seven,
            '8' => Self::Eight,
            '9' => Self::Nine,
            _ => panic!("'{}' is not a digit!", value),
        }
    }
}

impl From<u32> for Digit {
    #[inline]
    fn from(value: u32) -> Self {
        match value {
            0 => Self::Zero,
            1 => Self::One,
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            5 => Self::Five,
            6 => Self::Six,
            7 => Self::Seven,
            8 => Self::Eight,
            9 => Self::Nine,
            _ => panic!("'{}' is not a digit!", value),
        }
    }
}

impl From<Digit> for u32 {
    #[inline]
    fn from(value: Digit) -> Self {
        match value {
            Digit::Zero => 0,
            Digit::One => 1,
            Digit::Two => 2,
            Digit::Three => 3,
            Digit::Four => 4,
            Digit::Five => 5,
            Digit::Six => 6,
            Digit::Seven => 7,
            Digit::Eight => 8,
            Digit::Nine => 9,
        }
    }
}

impl Add for Digit {
    type Output = [Digit; 2];

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        let l: u32 = self.into();
        let r: u32 = rhs.into();

        let v = l + r;
        [
            Self::from(v / 10),
            Self::from(v % 10),
        ]
    }
}

impl Mul for Digit {
    type Output = [Digit; 2];

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        let l: u32 = self.into();
        let r: u32 = rhs.into();

        let v = l * r;
        [
            Self::from(v / 10),
            Self::from(v % 10),
        ]
    }
}

impl Div<Digit> for [Digit; 2] {
    /// `[quotient, remainder]`
    type Output = [Digit; 2];

    fn div(self, rhs: Digit) -> Self::Output {
        let [l10, l1] = self.map(u32::from);
        let r = u32::from(rhs);

        // * This can't occur in `Value::apply_divide` where this function is used.
        debug_assert!(l10 < r, "Quotient will be more than one digit");

        let v = 10 * l10 + l1;
        [
            Digit::from(v / r),
            Digit::from(v % r),
        ]
    }
}