//! Australian Business Number (ABN) validation and formatting using the official
//! Australian Taxation Office (ATO) weighted modulus-89 algorithm.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

const ABN_LEN: usize = 11;
const ABN_WEIGHTS: [u32; ABN_LEN] = [10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19];

/// Errors returned when parsing an Australian Business Number (ABN).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AbnError {
    /// The input contained characters other than ASCII digits, spaces, or hyphens.
    #[error("ABN must contain only digits, spaces, or hyphens.")]
    InvalidCharacters,
    /// The input did not contain exactly 11 digits after stripping spaces and hyphens.
    #[error("ABN must contain exactly 11 digits, found {found}.")]
    InvalidLength {
        /// Number of digits present in the input.
        found: usize,
    },
    /// The ABN began with zero, which is disallowed by the ATO format.
    #[error("ABN cannot start with 0.")]
    LeadingZero,
    /// The 11 digits failed the official ATO weighted modulus-89 checksum.
    #[error("ABN failed the ATO modulus-89 checksum.")]
    InvalidChecksum,
}

/// A validated 11-digit Australian Business Number (ABN).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Abn {
    digits: String,
}

impl Abn {
    /// Parses and validates an ABN string, stripping spaces and hyphens.
    ///
    /// # Errors
    ///
    /// Returns an [`AbnError`] if the input contains invalid characters, does not have
    /// exactly 11 digits, starts with `0`, or fails the ATO modulus-89 checksum.
    pub fn parse(input: &str) -> Result<Self, AbnError> {
        let mut digits = String::with_capacity(ABN_LEN);

        for ch in input.chars() {
            if ch.is_ascii_digit() {
                digits.push(ch);
            } else if ch == ' ' || ch == '-' {
                continue;
            } else {
                return Err(AbnError::InvalidCharacters);
            }
        }

        if digits.len() != ABN_LEN {
            return Err(AbnError::InvalidLength {
                found: digits.len(),
            });
        }

        let bytes = digits.as_bytes();
        if bytes[0] == b'0' {
            return Err(AbnError::LeadingZero);
        }

        let mut weighted_sum: u32 = 0;
        for (idx, (&byte, &weight)) in bytes.iter().zip(ABN_WEIGHTS.iter()).enumerate() {
            let mut digit = u32::from(byte - b'0');
            if idx == 0 {
                digit -= 1;
            }
            weighted_sum += digit * weight;
        }

        if !weighted_sum.is_multiple_of(89) {
            return Err(AbnError::InvalidChecksum);
        }

        Ok(Self { digits })
    }

    /// Returns the compact 11-digit ABN without spaces (for example, `"51824753556"`).
    #[must_use]
    pub fn digits(&self) -> &str {
        &self.digits
    }

    /// Formats the ABN using the standard ATO spacing `XX XXX XXX XXX`.
    #[must_use]
    pub fn formatted(&self) -> String {
        format!(
            "{} {} {} {}",
            &self.digits[0..2],
            &self.digits[2..5],
            &self.digits[5..8],
            &self.digits[8..11]
        )
    }
}

impl fmt::Display for Abn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {} {}",
            &self.digits[0..2],
            &self.digits[2..5],
            &self.digits[5..8],
            &self.digits[8..11]
        )
    }
}

impl FromStr for Abn {
    type Err = AbnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl AsRef<str> for Abn {
    fn as_ref(&self) -> &str {
        self.digits()
    }
}

impl Serialize for Abn {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.digits())
    }
}

impl<'de> Deserialize<'de> for Abn {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Returns `true` when the input is a valid Australian Business Number (ABN).
#[must_use]
pub fn is_valid_abn(input: &str) -> bool {
    Abn::parse(input).is_ok()
}

/// Parses an ABN and formats it as `XX XXX XXX XXX`.
///
/// # Errors
///
/// Returns an [`AbnError`] if the input is not a valid ABN.
pub fn format_abn(input: &str) -> Result<String, AbnError> {
    Abn::parse(input).map(|abn| abn.formatted())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_known_public_abns() {
        // The Australian Taxation Office's own ABN
        let ato = Abn::parse("51 824 753 556").expect("the ATO's ABN should be valid");
        assert_eq!(ato.digits(), "51824753556");
        assert_eq!(ato.formatted(), "51 824 753 556");
        assert_eq!(ato.to_string(), "51 824 753 556");

        // Hyphenated and compact forms
        assert_eq!(
            format_abn("51-824-753-556").expect("hyphenated ABN should pass"),
            "51 824 753 556"
        );
        assert!(is_valid_abn("51824753556"));
        // Telstra public ABN
        assert!(is_valid_abn("33 051 775 556"));
        // Commonwealth Bank public ABN
        assert!(is_valid_abn("48 123 123 124"));
    }

    #[test]
    fn rejects_invalid_abns() {
        assert_eq!(Abn::parse("51 824 753 557"), Err(AbnError::InvalidChecksum));
        assert_eq!(Abn::parse("01 824 753 556"), Err(AbnError::LeadingZero));
        assert_eq!(
            Abn::parse("51 824 753 55"),
            Err(AbnError::InvalidLength { found: 10 })
        );
        assert_eq!(
            Abn::parse("51 824 753 5560"),
            Err(AbnError::InvalidLength { found: 12 })
        );
        assert_eq!(
            Abn::parse("51 824 753 55A"),
            Err(AbnError::InvalidCharacters)
        );
        assert!(!is_valid_abn(""));
    }

    #[test]
    fn serde_round_trip() {
        let abn: Abn = serde_json::from_str("\"51 824 753 556\"").expect("valid ABN JSON");
        assert_eq!(serde_json::to_string(&abn).unwrap(), "\"51824753556\"");
        assert!(serde_json::from_str::<Abn>("\"51 824 753 557\"").is_err());
    }
}
