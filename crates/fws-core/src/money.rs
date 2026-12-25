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
    /// Arrondi à l'euro le plus proche (0,50 € s'éloigne de zéro).
    pub fn round(self) -> Money {
        Money((self.0.abs() + 50) / 100 * 100 * self.0.signum())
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
    /// Format français, arrondi à l'euro le plus proche : 1 234 568 €
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let r = self.round().0;
        let neg = r < 0;
        let eur = r.unsigned_abs() / 100;
        let digits = eur.to_string();
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                grouped.push('\u{202F}');
            }
            grouped.push(c);
        }
        write!(f, "{}{} €", if neg { "-" } else { "" }, grouped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_french() {
        assert_eq!(Money(123456789).to_string(), "1\u{202F}234\u{202F}568 €");
        assert_eq!(Money(-5).to_string(), "0 €");
        assert_eq!(Money::from_euros(40).to_string(), "40 €");
        // Exemples donnés par l'utilisateur.
        assert_eq!(Money(124_578).round(), Money::from_euros(1_246));
        assert_eq!(Money(87_500_042).round(), Money::from_euros(875_000));
        assert_eq!(Money(250_000_090).round(), Money::from_euros(2_500_001));
        assert_eq!(Money(-150).round(), Money::from_euros(-2));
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
