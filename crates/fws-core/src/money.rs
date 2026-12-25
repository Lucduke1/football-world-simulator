//! Monnaie : euro, stocké en centimes entiers (décision D-19). Jamais de flottant (§117).

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Neg, Sub};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct Money(pub i64);

impl Money {
    pub const ZERO: Money = Money(0);
    pub fn from_euros(euros: i64) -> Self {
        Money(euros * 100)
    }
    pub fn cents(self) -> i64 {
        self.0
    }
    pub fn checked_add(self, o: Money) -> Option<Money> {
        self.0.checked_add(o.0).map(Money)
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money {
        Money(self.0 - o.0)
    }
}
impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}

impl fmt::Display for Money {
    /// Format français : 1 234 567,89 €
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let neg = self.0 < 0;
        let abs = self.0.unsigned_abs();
        let (eur, cts) = (abs / 100, abs % 100);
        let digits = eur.to_string();
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                grouped.push('\u{202F}');
            }
            grouped.push(c);
        }
        write!(f, "{}{},{:02} €", if neg { "-" } else { "" }, grouped, cts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_french() {
        assert_eq!(Money(123456789).to_string(), "1\u{202F}234\u{202F}567,89 €");
        assert_eq!(Money(-5).to_string(), "-0,05 €");
        assert_eq!(Money::from_euros(40).to_string(), "40,00 €");
    }
    #[test]
    fn exact_sum() {
        // 0,10 € ajouté dix millions de fois : exactement 1 000 000 €, sans dérive.
        let mut m = Money::ZERO;
        for _ in 0..10_000_000 {
            m = m + Money(10);
        }
        assert_eq!(m, Money::from_euros(1_000_000));
    }
}
