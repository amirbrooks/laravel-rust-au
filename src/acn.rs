//! Australian Company Number (ACN) validation and formatting using the official
//! Australian Securities and Investments Commission (ASIC) weighted check-digit algorithm.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

const ACN_LEN: usize = 9;
const ACN_WEIGHTS: [u32; 8] = [8, 7, 6, 5, 4, 3, 2, 1];

/// Errors returned when parsing an Australian Company Number (ACN).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AcnError {
    /// The input contained characters other than ASCII digits, spaces, or hyphens.
    #[error("ACN must contain only digits, spaces, or hyphens.")]
    InvalidCharacters,
    /// The input did not contain exactly 9 digits after stripping spaces and hyphens.
    #[error("ACN must contain exactly 9 digits, found {found}.")]
    InvalidLength {
        /// Number of digits present in the input.
        found: usize,
    },
    /// The 9th digit did not match the official ASIC weighted check digit.
    #[error("ACN failed the ASIC check-digit verification.")]
    InvalidCheckDigit,
}

/// A validated 9-digit Australian Company Number (ACN).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Acn {
    digits: String,
}

impl Acn {
    /// Parses and validates an ACN string, stripping spaces and hyphens.
    ///
    /// # Errors
    ///
    /// Returns an [`AcnError`] if the input contains invalid characters, does not have
    /// exactly 9 digits, or fails the ASIC check-digit verification.
    pub fn parse(input: &str) -> Result<Self, AcnError> {
        let mut digits = String::with_capacity(ACN_LEN);

        for ch in input.chars() {
            if ch.is_ascii_digit() {
                digits.push(ch);
            } else if ch == ' ' || ch == '-' {
                continue;
            } else {
                return Err(AcnError::InvalidCharacters);
            }
        }

        if digits.len() != ACN_LEN {
            return Err(AcnError::InvalidLength {
                found: digits.len(),
            });
        }

        let bytes = digits.as_bytes();
        let weighted_sum: u32 = bytes[..8]
            .iter()
            .zip(ACN_WEIGHTS.iter())
            .map(|(&byte, &weight)| u32::from(byte - b'0') * weight)
            .sum();

        let expected_check_digit = (10 - (weighted_sum % 10)) % 10;
        let actual_check_digit = u32::from(bytes[8] - b'0');

        if actual_check_digit != expected_check_digit {
            return Err(AcnError::InvalidCheckDigit);
        }

        Ok(Self { digits })
    }

    /// Returns the compact 9-digit ACN without spaces (for example, `"004085616"`).
    #[must_use]
    pub fn digits(&self) -> &str {
        &self.digits
    }

    /// Formats the ACN using the standard ASIC spacing `XXX XXX XXX`.
    #[must_use]
    pub fn formatted(&self) -> String {
        format!(
            "{} {} {}",
            &self.digits[0..3],
            &self.digits[3..6],
            &self.digits[6..9]
        )
    }
}

impl fmt::Display for Acn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}",
            &self.digits[0..3],
            &self.digits[3..6],
            &self.digits[6..9]
        )
    }
}

impl FromStr for Acn {
    type Err = AcnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl AsRef<str> for Acn {
    fn as_ref(&self) -> &str {
        self.digits()
    }
}

impl Serialize for Acn {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.digits())
    }
}

impl<'de> Deserialize<'de> for Acn {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Returns `true` when the input is a valid Australian Company Number (ACN).
#[must_use]
pub fn is_valid_acn(input: &str) -> bool {
    Acn::parse(input).is_ok()
}

/// Parses an ACN and formats it as `XXX XXX XXX`.
///
/// # Errors
///
/// Returns an [`AcnError`] if the input is not a valid ACN.
pub fn format_acn(input: &str) -> Result<String, AcnError> {
    Acn::parse(input).map(|acn| acn.formatted())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_known_public_acns() {
        // BP Australia, on the Australian Business Register
        let acn = Acn::parse("004 085 616").expect("BP Australia's ACN should be valid");
        assert_eq!(acn.digits(), "004085616");
        assert_eq!(acn.formatted(), "004 085 616");
        assert_eq!(acn.to_string(), "004 085 616");

        assert_eq!(
            format_acn("004-085-616").expect("hyphenated ACN should pass"),
            "004 085 616"
        );
        assert!(is_valid_acn("004085616"));
        // Telstra ACN
        assert!(is_valid_acn("051 775 556"));
        // Check digit 0 case: 000 000 000 -> (10 - 0) % 10 == 0
        assert!(is_valid_acn("000 000 000"));
        // Check digit 9 case: 000 000 019
        assert!(is_valid_acn("000 000 019"));
    }

    #[test]
    fn rejects_invalid_acns() {
        assert_eq!(Acn::parse("004 085 617"), Err(AcnError::InvalidCheckDigit));
        assert_eq!(
            Acn::parse("004 085 61"),
            Err(AcnError::InvalidLength { found: 8 })
        );
        assert_eq!(
            Acn::parse("004 085 6160"),
            Err(AcnError::InvalidLength { found: 10 })
        );
        assert_eq!(Acn::parse("004 085 61X"), Err(AcnError::InvalidCharacters));
        assert!(!is_valid_acn(""));
    }

    #[test]
    fn serde_round_trip() {
        let acn: Acn = serde_json::from_str("\"004 085 616\"").expect("valid ACN JSON");
        assert_eq!(serde_json::to_string(&acn).unwrap(), "\"004085616\"");
        assert!(serde_json::from_str::<Acn>("\"004 085 615\"").is_err());
    }
}
