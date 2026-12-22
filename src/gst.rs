//! Exact integer-cent Australian Goods and Services Tax (GST) calculations.
//!
//! All calculations use integer cents (`i64`) with `i128` intermediate arithmetic to avoid
//! floating-point drift. Under Australian Taxation Office (ATO) tax-invoice rounding rules,
//! GST is 10% of the GST-exclusive price rounded half-away-from-zero (`10.5c -> 11c`) by
//! default, with [`RoundingMode::HalfEven`] explicitly selectable. The GST component of a
//! GST-inclusive price is 1/11th of the total.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;

/// Rounding strategy applied to exact half-cent ties (such as 10% of 105 cents = 10.5 cents).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoundingMode {
    /// Rounds ties away from zero (`10.5c -> 11c`, standard ATO tax-invoice rounding). Default.
    #[default]
    HalfAwayFromZero,
    /// Rounds ties to the nearest even cent (`10.5c -> 10c`, `11.5c -> 12c`, banker's rounding).
    HalfEven,
}

/// Errors returned by checked GST calculations and validated breakdown construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum GstError {
    /// Adding the GST component exceeded the `i64` cent range.
    #[error("GST calculation overflowed the i64 cent range.")]
    Overflow,
    /// Supplied cent components violated `ex_gst_cents + gst_cents == inc_gst_cents`.
    #[error(
        "Invalid GST breakdown: ex_gst_cents ({ex_gst_cents}) + gst_cents ({gst_cents}) != inc_gst_cents ({inc_gst_cents})."
    )]
    InvariantViolation {
        /// Supplied ex-GST cents.
        ex_gst_cents: i64,
        /// Supplied GST cents.
        gst_cents: i64,
        /// Supplied inc-GST cents.
        inc_gst_cents: i64,
    },
}

/// Exact integer-cent breakdown of an Australian GST amount.
///
/// Fields are private so the invariant `ex_gst_cents + gst_cents == inc_gst_cents` is always
/// preserved across constructors and deserialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct GstBreakdown {
    ex_gst_cents: i64,
    gst_cents: i64,
    inc_gst_cents: i64,
}

#[derive(Deserialize)]
struct RawGstBreakdown {
    ex_gst_cents: i64,
    gst_cents: i64,
    inc_gst_cents: i64,
}

impl<'de> Deserialize<'de> for GstBreakdown {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawGstBreakdown::deserialize(deserializer)?;
        Self::from_parts(raw.ex_gst_cents, raw.gst_cents, raw.inc_gst_cents)
            .map_err(serde::de::Error::custom)
    }
}

impl GstBreakdown {
    /// Constructs a validated breakdown from explicit cent components.
    ///
    /// # Errors
    ///
    /// Returns [`GstError::InvariantViolation`] if `ex_gst_cents + gst_cents != inc_gst_cents`
    /// or overflows `i64`.
    pub fn from_parts(
        ex_gst_cents: i64,
        gst_cents: i64,
        inc_gst_cents: i64,
    ) -> Result<Self, GstError> {
        if ex_gst_cents.checked_add(gst_cents) != Some(inc_gst_cents) {
            return Err(GstError::InvariantViolation {
                ex_gst_cents,
                gst_cents,
                inc_gst_cents,
            });
        }
        Ok(Self {
            ex_gst_cents,
            gst_cents,
            inc_gst_cents,
        })
    }

    /// Computes GST (10%) from a GST-exclusive amount in cents using ATO default
    /// [`RoundingMode::HalfAwayFromZero`] (`10.5c -> 11c`).
    ///
    /// # Panics
    ///
    /// Panics if `ex_gst_cents + gst_cents` overflows `i64`. Use [`Self::checked_from_ex_gst`]
    /// when validating untrusted extreme values.
    #[must_use]
    pub fn from_ex_gst(ex_gst_cents: i64) -> Self {
        Self::checked_from_ex_gst_with_rounding(ex_gst_cents, RoundingMode::default())
            .expect("GST calculation overflowed i64")
    }

    /// Computes GST (10%) from a GST-exclusive amount in cents with an explicit [`RoundingMode`].
    ///
    /// # Panics
    ///
    /// Panics if `ex_gst_cents + gst_cents` overflows `i64`.
    #[must_use]
    pub fn from_ex_gst_with_rounding(ex_gst_cents: i64, rounding: RoundingMode) -> Self {
        Self::checked_from_ex_gst_with_rounding(ex_gst_cents, rounding)
            .expect("GST calculation overflowed i64")
    }

    /// Checked version of [`Self::from_ex_gst`] using [`RoundingMode::HalfAwayFromZero`].
    ///
    /// # Errors
    ///
    /// Returns [`GstError::Overflow`] if the GST-inclusive total exceeds `i64`.
    pub fn checked_from_ex_gst(ex_gst_cents: i64) -> Result<Self, GstError> {
        Self::checked_from_ex_gst_with_rounding(ex_gst_cents, RoundingMode::default())
    }

    /// Checked version of [`Self::from_ex_gst_with_rounding`].
    ///
    /// # Errors
    ///
    /// Returns [`GstError::Overflow`] if the GST-inclusive total exceeds `i64`.
    pub fn checked_from_ex_gst_with_rounding(
        ex_gst_cents: i64,
        rounding: RoundingMode,
    ) -> Result<Self, GstError> {
        let gst_i128 = round_div_i128(i128::from(ex_gst_cents), 10, rounding);
        let gst_cents = i64::try_from(gst_i128).map_err(|_| GstError::Overflow)?;
        let inc_gst_cents = ex_gst_cents
            .checked_add(gst_cents)
            .ok_or(GstError::Overflow)?;

        Ok(Self {
            ex_gst_cents,
            gst_cents,
            inc_gst_cents,
        })
    }

    /// Extracts GST from a GST-inclusive amount in cents using the ATO 1/11th rule.
    ///
    /// Because 11 is odd, exact half-cent ties cannot occur, so nearest-cent rounding is
    /// unambiguous. The GST-exclusive component is computed as `inc_gst_cents - gst_cents`
    /// so `ex_gst_cents + gst_cents == inc_gst_cents` always holds.
    #[must_use]
    pub fn from_inc_gst(inc_gst_cents: i64) -> Self {
        let gst_i128 = round_div_i128(i128::from(inc_gst_cents), 11, RoundingMode::default());
        let gst_cents = i64::try_from(gst_i128).expect("1/11th of i64 fits in i64");
        let ex_gst_cents = inc_gst_cents - gst_cents;

        Self {
            ex_gst_cents,
            gst_cents,
            inc_gst_cents,
        }
    }

    /// Returns the amount excluding GST, in integer cents.
    #[must_use]
    pub const fn ex_gst_cents(self) -> i64 {
        self.ex_gst_cents
    }

    /// Returns the GST component, in integer cents.
    #[must_use]
    pub const fn gst_cents(self) -> i64 {
        self.gst_cents
    }

    /// Returns the total amount including GST, in integer cents.
    #[must_use]
    pub const fn inc_gst_cents(self) -> i64 {
        self.inc_gst_cents
    }

    /// Formats the GST-exclusive amount as an AUD currency string (for example, `"$10.00"`).
    #[must_use]
    pub fn formatted_ex_gst(&self) -> String {
        format_aud(self.ex_gst_cents)
    }

    /// Formats the GST component as an AUD currency string (for example, `"$1.00"`).
    #[must_use]
    pub fn formatted_gst(&self) -> String {
        format_aud(self.gst_cents)
    }

    /// Formats the GST-inclusive total as an AUD currency string (for example, `"$11.00"`).
    #[must_use]
    pub fn formatted_inc_gst(&self) -> String {
        format_aud(self.inc_gst_cents)
    }
}

impl fmt::Display for GstBreakdown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ex GST + {} GST = {} inc GST",
            self.formatted_ex_gst(),
            self.formatted_gst(),
            self.formatted_inc_gst()
        )
    }
}

/// Formats integer cents as an Australian Dollar string (for example, `123456 -> "$1,234.56"`).
#[must_use]
pub fn format_aud(cents: i64) -> String {
    let negative = cents < 0;
    let abs_cents = cents.unsigned_abs();
    let dollars = abs_cents / 100;
    let remainder = abs_cents % 100;

    let dollars_str = format_with_commas(dollars);
    if negative {
        format!("-${dollars_str}.{remainder:02}")
    } else {
        format!("${dollars_str}.{remainder:02}")
    }
}

fn format_with_commas(value: u64) -> String {
    let raw = value.to_string();
    let mut out = String::with_capacity(raw.len() + raw.len() / 3);
    let len = raw.len();

    for (idx, ch) in raw.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }

    out
}

fn round_div_i128(numerator: i128, divisor: i128, rounding: RoundingMode) -> i128 {
    debug_assert!(divisor > 0);
    let quotient = numerator / divisor;
    let remainder = numerator % divisor;
    let twice_abs_rem = remainder.abs() * 2;

    if twice_abs_rem < divisor {
        return quotient;
    }

    let step = if numerator >= 0 { 1 } else { -1 };

    if twice_abs_rem > divisor {
        return quotient + step;
    }

    // Exact half tie: twice_abs_rem == divisor
    match rounding {
        RoundingMode::HalfAwayFromZero => quotient + step,
        RoundingMode::HalfEven => {
            if quotient % 2 == 0 {
                quotient
            } else {
                quotient + step
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_gst_from_ex_gst_with_ato_half_away_from_zero_default() {
        let exact = GstBreakdown::from_ex_gst(10_000);
        assert_eq!(exact.ex_gst_cents(), 10_000);
        assert_eq!(exact.gst_cents(), 1_000);
        assert_eq!(exact.inc_gst_cents(), 11_000);

        // Default ATO tax-invoice rounding: 10.5c -> 11c, 11.5c -> 12c
        let tie_105 = GstBreakdown::from_ex_gst(105);
        assert_eq!(tie_105.gst_cents(), 11);
        assert_eq!(tie_105.inc_gst_cents(), 116);

        let tie_115 = GstBreakdown::from_ex_gst(115);
        assert_eq!(tie_115.gst_cents(), 12);
        assert_eq!(tie_115.inc_gst_cents(), 127);

        // Explicit HalfEven (banker's rounding): 10.5c -> 10c, 11.5c -> 12c
        let half_even_105 = GstBreakdown::from_ex_gst_with_rounding(105, RoundingMode::HalfEven);
        assert_eq!(half_even_105.gst_cents(), 10);
        assert_eq!(half_even_105.inc_gst_cents(), 115);

        let half_even_115 = GstBreakdown::from_ex_gst_with_rounding(115, RoundingMode::HalfEven);
        assert_eq!(half_even_115.gst_cents(), 12);
        assert_eq!(half_even_115.inc_gst_cents(), 127);

        // Non-tie rounding
        let nine_ninety_nine = GstBreakdown::from_ex_gst(999); // 99.9 -> 100
        assert_eq!(nine_ninety_nine.gst_cents(), 100);
        assert_eq!(nine_ninety_nine.inc_gst_cents(), 1_099);
    }

    #[test]
    fn calculates_gst_from_inc_gst_using_ato_eleventh_rule() {
        let exact = GstBreakdown::from_inc_gst(11_000);
        assert_eq!(exact.ex_gst_cents(), 10_000);
        assert_eq!(exact.gst_cents(), 1_000);
        assert_eq!(exact.inc_gst_cents(), 11_000);

        // $10.00 inc GST -> 1000 / 11 = 90.909... -> $0.91 GST, $9.09 ex GST
        let ten_dollars = GstBreakdown::from_inc_gst(1_000);
        assert_eq!(ten_dollars.gst_cents(), 91);
        assert_eq!(ten_dollars.ex_gst_cents(), 909);
        assert_eq!(ten_dollars.ex_gst_cents() + ten_dollars.gst_cents(), 1_000);

        // Boundary 5c vs 6c (5/11 = 0.454 -> 0c, 6/11 = 0.545 -> 1c)
        assert_eq!(GstBreakdown::from_inc_gst(5).gst_cents(), 0);
        assert_eq!(GstBreakdown::from_inc_gst(6).gst_cents(), 1);

        // Zero amount
        let zero = GstBreakdown::from_inc_gst(0);
        assert_eq!(zero.ex_gst_cents(), 0);
        assert_eq!(zero.gst_cents(), 0);
        assert_eq!(zero.inc_gst_cents(), 0);
    }

    #[test]
    fn handles_negative_credit_notes_and_overflow() {
        let credit = GstBreakdown::from_inc_gst(-1_000);
        assert_eq!(credit.gst_cents(), -91);
        assert_eq!(credit.ex_gst_cents(), -909);
        assert_eq!(credit.inc_gst_cents(), -1_000);

        // HalfAwayFromZero on -10.5c -> -11c
        let tie_neg = GstBreakdown::from_ex_gst(-105);
        assert_eq!(tie_neg.gst_cents(), -11);
        assert_eq!(tie_neg.inc_gst_cents(), -116);

        // Explicit HalfEven on -10.5c -> -10c
        let tie_neg_even = GstBreakdown::from_ex_gst_with_rounding(-105, RoundingMode::HalfEven);
        assert_eq!(tie_neg_even.gst_cents(), -10);
        assert_eq!(tie_neg_even.inc_gst_cents(), -115);

        assert_eq!(
            GstBreakdown::checked_from_ex_gst(i64::MAX),
            Err(GstError::Overflow)
        );
        assert_eq!(
            GstBreakdown::checked_from_ex_gst(i64::MIN),
            Err(GstError::Overflow)
        );
    }

    #[test]
    fn validates_invariant_on_from_parts_and_deserialization() {
        let valid = GstBreakdown::from_parts(1_000, 100, 1_100).unwrap();
        let json = serde_json::to_string(&valid).unwrap();
        let decoded: GstBreakdown = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, valid);

        assert!(matches!(
            GstBreakdown::from_parts(1_000, 100, 999),
            Err(GstError::InvariantViolation { .. })
        ));
        assert!(
            serde_json::from_str::<GstBreakdown>(
                r#"{"ex_gst_cents":1000,"gst_cents":100,"inc_gst_cents":999}"#
            )
            .is_err()
        );
    }

    #[test]
    fn formats_aud_strings() {
        assert_eq!(format_aud(0), "$0.00");
        assert_eq!(format_aud(5), "$0.05");
        assert_eq!(format_aud(123_456), "$1,234.56");
        assert_eq!(format_aud(-123_456), "-$1,234.56");
        assert_eq!(
            GstBreakdown::from_ex_gst(10_000).to_string(),
            "$100.00 ex GST + $10.00 GST = $110.00 inc GST"
        );
    }
}
