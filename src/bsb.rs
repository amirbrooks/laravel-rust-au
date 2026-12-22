//! Australian Bank-State-Branch (BSB) validation, formatting, and larger-bank prefix lookup.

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

    /// Looks up the larger Australian bank that this BSB prefix belongs to.
    ///
    /// Returns `None` for smaller banks; an unknown prefix does not make a BSB invalid.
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

/// BSB prefixes and the bank each one belongs to.
///
/// Covers the larger banks only. Checked against AusPayNet's "Key to abbreviations and BSB
/// numbers" on 22 December 2026. A two-digit prefix covers every BSB that starts with it.
const BANK_PREFIXES: [(&str, &str); 41] = [
    ("01", ANZ),
    ("03", WESTPAC),
    ("04", WESTPAC),
    ("05", NAB),
    ("06", CBA),
    ("08", NAB),
    ("10", "BankSA"),
    ("11", ST_GEORGE),
    ("12", "Bank of Queensland"),
    ("16", CBA),
    ("17", CBA),
    ("18", "Macquarie Bank"),
    ("19", BANK_OF_MELBOURNE),
    ("20", NAB),
    ("27", ANZ),
    ("28", ANZ),
    ("30", "Bankwest"),
    ("33", ST_GEORGE),
    ("34", "HSBC Bank Australia"),
    ("40", CBA),
    ("42", CBA),
    ("48", "Suncorp Bank"),
    ("52", CBA),
    ("55", BANK_OF_MELBOURNE),
    ("60", CBA),
    ("62", NAB),
    ("71", ANZ),
    ("73", WESTPAC),
    ("74", WESTPAC),
    ("75", NAB),
    ("76", CBA),
    ("78", NAB),
    ("80", "Cuscal"),
    ("86", CBA),
    ("610", "Adelaide Bank"),
    ("633", "Bendigo Bank"),
    ("638", HERITAGE),
    ("650", "Newcastle Permanent"),
    ("880", HERITAGE),
    ("923", "ING Bank (Australia)"),
    ("944", "ME Bank"),
];

const ANZ: &str = "Australia and New Zealand Banking Group (ANZ)";
const WESTPAC: &str = "Westpac Banking Corporation";
const CBA: &str = "Commonwealth Bank of Australia (CBA)";
const NAB: &str = "National Australia Bank (NAB)";
const ST_GEORGE: &str = "St.George Bank";
const BANK_OF_MELBOURNE: &str = "Bank of Melbourne";
const HERITAGE: &str = "Heritage Bank";

/// Looks up a larger Australian bank by a 2-digit or 3-digit BSB prefix (or full BSB digits).
///
/// Returns `None` for smaller banks, so `None` doesn't mean that a BSB is wrong. The BSB says who
/// issued it, not which brand the customer sees: smaller banks and apps can use another bank's.
#[must_use]
pub fn lookup_bank_by_prefix(prefix: &str) -> Option<&'static str> {
    let digits: String = prefix.chars().filter(char::is_ascii_digit).collect();
    BANK_PREFIXES
        .iter()
        .find(|(known, _)| digits.starts_with(known))
        .map(|(_, bank)| *bank)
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
    fn names_the_bank_for_every_prefix_it_owns() {
        for (bsb, bank) in [
            ("480-000", "Suncorp Bank"),
            ("484-799", "Suncorp Bank"),
            ("100-000", "BankSA"),
            ("105-000", "BankSA"),
            ("186-300", "Macquarie Bank"),
            ("190-000", "Bank of Melbourne"),
            ("193-879", "Bank of Melbourne"),
            ("332-000", "St.George Bank"),
            ("762-000", "Commonwealth Bank of Australia (CBA)"),
            ("783-000", "National Australia Bank (NAB)"),
            ("733-000", "Westpac Banking Corporation"),
            ("802-985", "Cuscal"),
            ("805-050", "Cuscal"),
            ("880-000", "Heritage Bank"),
        ] {
            assert_eq!(Bsb::parse(bsb).unwrap().bank_name(), Some(bank), "{bsb}");
        }
        // Real prefixes of smaller or foreign banks, which the table leaves out.
        for bsb in ["020-000", "140-000", "240-000", "630-000", "640-000"] {
            assert_eq!(Bsb::parse(bsb).unwrap().bank_name(), None, "{bsb}");
        }
    }

    #[test]
    fn no_prefix_hides_another() {
        for (index, (prefix, _)) in BANK_PREFIXES.iter().enumerate() {
            assert!(prefix.bytes().all(|byte| byte.is_ascii_digit()));
            for (other, _) in &BANK_PREFIXES[index + 1..] {
                assert!(!prefix.starts_with(other) && !other.starts_with(prefix));
            }
        }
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
