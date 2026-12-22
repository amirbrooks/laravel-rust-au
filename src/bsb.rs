//! Australian Bank-State-Branch (BSB) validation, formatting, and major bank prefix lookup.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

const BSB_LEN: usize = 6;

/// Errors returned when parsing an Australian BSB code.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BsbError {
    /// The input contained characters other than ASCII digits, spaces, or hyphens.
    #[error("BSB must contain only digits, spaces, or hyphens.")]
    InvalidCharacters,
    /// The input did not contain exactly 6 digits after stripping spaces and hyphens.
    #[error("BSB must contain exactly 6 digits, found {found}.")]
    InvalidLength {
        /// Number of digits present in the input.
        found: usize,
    },
}

/// A validated 6-digit Australian Bank-State-Branch (BSB) number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bsb {
    digits: String,
}

impl Bsb {
    /// Parses and validates a 6-digit BSB string, stripping spaces and hyphens.
    ///
    /// # Errors
    ///
    /// Returns a [`BsbError`] if the input contains invalid characters or does not have
    /// exactly 6 ASCII digits.
    pub fn parse(input: &str) -> Result<Self, BsbError> {
        let mut digits = String::with_capacity(BSB_LEN);

        for ch in input.chars() {
            if ch.is_ascii_digit() {
                digits.push(ch);
            } else if ch == ' ' || ch == '-' {
                continue;
            } else {
                return Err(BsbError::InvalidCharacters);
            }
        }

        if digits.len() != BSB_LEN {
            return Err(BsbError::InvalidLength {
                found: digits.len(),
            });
        }

        Ok(Self { digits })
    }

    /// Returns the compact 6-digit BSB without hyphens (for example, `"063000"`).
    #[must_use]
    pub fn digits(&self) -> &str {
        &self.digits
    }

    /// Returns the 2-digit bank prefix (for example, `"06"`).
    #[must_use]
    pub fn bank_prefix(&self) -> &str {
        &self.digits[0..2]
    }

    /// Returns the 3-digit prefix (for example, `"633"`).
    #[must_use]
    pub fn prefix_3(&self) -> &str {
        &self.digits[0..3]
    }

    /// Formats the BSB using the standard `XXX-XXX` format.
    #[must_use]
    pub fn formatted(&self) -> String {
        format!("{}-{}", &self.digits[0..3], &self.digits[3..6])
    }

    /// Looks up the major Australian financial institution associated with this BSB prefix.
    ///
    /// Returns `None` for smaller or unmapped institutions; an unknown prefix does not
    /// make a BSB invalid.
    #[must_use]
    pub fn bank_name(&self) -> Option<&'static str> {
        lookup_bank_by_prefix(&self.digits)
    }
}

impl fmt::Display for Bsb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", &self.digits[0..3], &self.digits[3..6])
    }
}

impl FromStr for Bsb {
    type Err = BsbError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl AsRef<str> for Bsb {
    fn as_ref(&self) -> &str {
        self.digits()
    }
}

impl Serialize for Bsb {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.formatted())
    }
}

impl<'de> Deserialize<'de> for Bsb {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Looks up a major Australian bank by a 2-digit or 3-digit BSB prefix (or full BSB digits).
///
/// More specific 3-digit prefixes are checked before 2-digit prefixes.
#[must_use]
pub fn lookup_bank_by_prefix(prefix: &str) -> Option<&'static str> {
    let digits: String = prefix.chars().filter(char::is_ascii_digit).collect();

    if digits.len() >= 3 {
        let specific = match &digits[0..3] {
            "105" => Some("BankSA"),
            "182" => Some("Macquarie Bank"),
            "193" | "194" | "195" => Some("Bank of Melbourne"),
            "484" => Some("Suncorp Bank"),
            "610" => Some("Adelaide Bank"),
            "633" => Some("Bendigo Bank"),
            "638" => Some("Heritage Bank"),
            "650" => Some("Newcastle Permanent"),
            "802" => Some("Cuscal"),
            "923" => Some("ING Bank (Australia)"),
            "944" => Some("ME Bank"),
            _ => None,
        };
        if specific.is_some() {
            return specific;
        }
    }

    if digits.len() >= 2 {
        return match &digits[0..2] {
            "01" => Some("Australia and New Zealand Banking Group (ANZ)"),
            "03" | "73" => Some("Westpac Banking Corporation"),
            "06" => Some("Commonwealth Bank of Australia (CBA)"),
            "08" => Some("National Australia Bank (NAB)"),
            "11" => Some("St.George Bank"),
            "12" => Some("Bank of Queensland"),
            "18" => Some("Macquarie Bank"),
            "30" => Some("Bankwest"),
            "34" => Some("HSBC Bank Australia"),
            _ => None,
        };
    }

    None
}

/// Returns `true` when the input is a syntactically valid 6-digit Australian BSB.
#[must_use]
pub fn is_valid_bsb(input: &str) -> bool {
    Bsb::parse(input).is_ok()
}

/// Parses a BSB and formats it as `XXX-XXX`.
///
/// # Errors
///
/// Returns a [`BsbError`] if the input is not a valid 6-digit BSB.
pub fn format_bsb(input: &str) -> Result<String, BsbError> {
    Bsb::parse(input).map(|bsb| bsb.formatted())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_formats_bsbs() {
        let bsb = Bsb::parse("063 000").expect("valid BSB");
        assert_eq!(bsb.digits(), "063000");
        assert_eq!(bsb.formatted(), "063-000");
        assert_eq!(bsb.to_string(), "063-000");
        assert_eq!(
            bsb.bank_name(),
            Some("Commonwealth Bank of Australia (CBA)")
        );

        assert_eq!(format_bsb("083004").unwrap(), "083-004");
        assert_eq!(
            Bsb::parse("083-004").unwrap().bank_name(),
            Some("National Australia Bank (NAB)")
        );
        assert_eq!(
            Bsb::parse("013-006").unwrap().bank_name(),
            Some("Australia and New Zealand Banking Group (ANZ)")
        );
        assert_eq!(
            Bsb::parse("033-002").unwrap().bank_name(),
            Some("Westpac Banking Corporation")
        );
        assert_eq!(
            Bsb::parse("633-000").unwrap().bank_name(),
            Some("Bendigo Bank")
        );
        assert_eq!(
            Bsb::parse("182-512").unwrap().bank_name(),
            Some("Macquarie Bank")
        );
        assert_eq!(
            Bsb::parse("923-100").unwrap().bank_name(),
            Some("ING Bank (Australia)")
        );
        assert_eq!(Bsb::parse("999-999").unwrap().bank_name(), None);
    }

    #[test]
    fn maps_suncorp_only_for_484_prefix() {
        assert_eq!(
            Bsb::parse("484-799").unwrap().bank_name(),
            Some("Suncorp Bank")
        );
        assert_eq!(lookup_bank_by_prefix("484"), Some("Suncorp Bank"));
        assert_eq!(Bsb::parse("480-000").unwrap().bank_name(), None);
        assert_eq!(Bsb::parse("482-000").unwrap().bank_name(), None);
        assert_eq!(lookup_bank_by_prefix("48"), None);
    }

    #[test]
    fn rejects_invalid_bsbs() {
        assert_eq!(
            Bsb::parse("06300"),
            Err(BsbError::InvalidLength { found: 5 })
        );
        assert_eq!(
            Bsb::parse("0630001"),
            Err(BsbError::InvalidLength { found: 7 })
        );
        assert_eq!(Bsb::parse("063-00A"), Err(BsbError::InvalidCharacters));
        assert!(!is_valid_bsb(""));
    }
}
