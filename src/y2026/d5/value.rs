use super::button::Button;
use super::digit::Digit;

#[derive(Debug, Clone)]
pub struct Value {
    digits: Vec<Digit>,
}

impl Value {
    #[inline]
    pub fn new() -> Self {
        Self {
            digits: vec![Digit::Zero],
        }
    }
    
    pub fn num_digits(&self) -> usize {
        self.digits.len()
    }

    pub fn apply(&mut self, button: &Button) {
        match button {
            Button::Append(a) => self.apply_append(*a),
            Button::Multiply(a) => self.apply_multiply(*a),
            Button::Divide(a) => { self.apply_divide(*a); },
            Button::Replace(a, b) => self.apply_replace(*a, *b),
            Button::Octal => self.apply_octal(),
            Button::Backspace => self.apply_backspace(),
        };
    }

    fn apply_append(&mut self, a: Digit) {
        if self.is_zero() {
            self.digits.pop();
        }
        self.digits.push(a)
    }

    fn apply_multiply(&mut self, a: Digit) {
        if self.is_zero() {
            return;
        }

        if a == Digit::Zero {
            self.digits.clear();
            self.digits.push(Digit::Zero);
            return;
        }

        let mut carry = Digit::Zero;

        for v in self.digits.iter_mut().rev() {
            let [m10, m1] = *v * a;
            let [s10, s1] = m1 + carry;
            let [c10, c1] = m10 + s10;

            debug_assert_eq!(c10, Digit::Zero);

            *v = s1;
            carry = c1;
        }

        if carry != Digit::Zero {
            self.digits.insert(0, carry);
        }
    }

    /// Returns the leftover digit for use in `apply_octal`.
    fn apply_divide(&mut self, a: Digit) -> Digit {
        debug_assert_ne!(a, Digit::Zero, "Cannot divide by zero!");

        if self.is_zero() {
            return Digit::Zero;
        }

        let mut remainder = Digit::Zero;

        for v in self.digits.iter_mut() {
            let [d1, d01] = [remainder, *v] / a;
            *v = d1;
            remainder = d01;
        }

        if let [Digit::Zero, _, ..] = self.digits[..] {
            self.digits.remove(0);
        }

        return remainder;
    }

    fn apply_replace(&mut self, a: Digit, b: Digit) {
        for v in self.digits.iter_mut() {
            if *v == a {
                *v = b;
            }
        }
    }

    fn apply_octal(&mut self) {
        if self.is_zero() {
            return;
        }

        // ? https://en.wikipedia.org/wiki/Octal#Decimal_to_octal_conversion
        // * Repeatedly dividing the input value by 8; the octal value is formed from the remainder of each division.

        let mut octal = Vec::new();

        while !self.is_zero() {
            if self.digits.is_empty() {
                panic!();
            }
            let remainder = self.apply_divide(Digit::Eight);
            octal.push(remainder)
        }

        octal.reverse();
        self.digits = octal;
    }

    fn apply_backspace(&mut self) {
        self.digits.pop();
        if self.digits.is_empty() {
            self.digits.push(Digit::Zero);
        }
    }

    fn is_zero(&self) -> bool {
        self.digits == [Digit::Zero]
    }
}

impl From<&Value> for u32 {
    fn from(value: &Value) -> Self {
        let mut result = 0;
        let len = value.digits.len();
        for (i, &d) in value.digits.iter().enumerate() {
            let e = (len - i - 1) as u32;
            result += u32::from(d) * u32::pow(10, e);
        }
        return result;
    }
}