//! Australian states, territories, primary IANA timezones, and Australia Post postcode range validation.
//!
//! [`AuPostcode`] validates the 4-digit format and official Australia Post state/territory range
//! allocations (including known shared border postcodes and LVR/PO Box ranges). It does not query
//! a live Australia Post directory to verify whether a specific LVR or PO Box number is currently
//! assigned.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

/// Australian state or mainland territory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AuState {
    /// New South Wales.
    Nsw,
    /// Victoria.
    Vic,
    /// Queensland.
    Qld,
    /// Western Australia.
    Wa,
    /// South Australia.
    Sa,
    /// Tasmania.
    Tas,
    /// Australian Capital Territory.
    Act,
    /// Northern Territory.
    Nt,
}

/// Error returned when parsing an [`AuState`] from a string.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("Unknown Australian state or territory: `{0}`.")]
pub struct AuStateError(pub String);

const ONLY_NSW: &[AuState] = &[AuState::Nsw];
const ONLY_VIC: &[AuState] = &[AuState::Vic];
const ONLY_QLD: &[AuState] = &[AuState::Qld];
const ONLY_WA: &[AuState] = &[AuState::Wa];
const ONLY_SA: &[AuState] = &[AuState::Sa];
const ONLY_TAS: &[AuState] = &[AuState::Tas];
const ONLY_ACT: &[AuState] = &[AuState::Act];
const ONLY_NT: &[AuState] = &[AuState::Nt];

// Postcodes that Australia Post uses in more than one state (primary state listed first).
// Each pair was checked against the postcode search on auspost.com.au on 22 December 2026.
const BORDER_NT_SA_WA: &[AuState] = &[AuState::Nt, AuState::Sa, AuState::Wa];
const BORDER_ACT_NSW: &[AuState] = &[AuState::Act, AuState::Nsw];
const BORDER_NSW_ACT: &[AuState] = &[AuState::Nsw, AuState::Act];
const BORDER_NSW_QLD: &[AuState] = &[AuState::Nsw, AuState::Qld];
const BORDER_VIC_NSW: &[AuState] = &[AuState::Vic, AuState::Nsw];
const BORDER_QLD_NSW: &[AuState] = &[AuState::Qld, AuState::Nsw];
const BORDER_QLD_NT: &[AuState] = &[AuState::Qld, AuState::Nt];

impl AuState {
    /// All eight Australian states and mainland territories.
    pub const ALL: [Self; 8] = [
        Self::Nsw,
        Self::Vic,
        Self::Qld,
        Self::Wa,
        Self::Sa,
        Self::Tas,
        Self::Act,
        Self::Nt,
    ];

    /// Standard uppercase abbreviation (for example, `"VIC"` or `"NSW"`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Nsw => "NSW",
            Self::Vic => "VIC",
            Self::Qld => "QLD",
            Self::Wa => "WA",
            Self::Sa => "SA",
            Self::Tas => "TAS",
            Self::Act => "ACT",
            Self::Nt => "NT",
        }
    }

    /// Full English name of the state or territory.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nsw => "New South Wales",
            Self::Vic => "Victoria",
            Self::Qld => "Queensland",
            Self::Wa => "Western Australia",
            Self::Sa => "South Australia",
            Self::Tas => "Tasmania",
            Self::Act => "Australian Capital Territory",
            Self::Nt => "Northern Territory",
        }
    }

    /// Primary canonical IANA timezone identifier for the state or territory.
    ///
    /// Note that the canonical IANA zone for ACT is `"Australia/Sydney"`.
    #[must_use]
    pub const fn iana_timezone(self) -> &'static str {
        match self {
            Self::Nsw | Self::Act => "Australia/Sydney",
            Self::Vic => "Australia/Melbourne",
            Self::Qld => "Australia/Brisbane",
            Self::Wa => "Australia/Perth",
            Self::Sa => "Australia/Adelaide",
            Self::Tas => "Australia/Hobart",
            Self::Nt => "Australia/Darwin",
        }
    }

    /// Returns all states/territories associated with a numeric postcode allocation, with the
    /// primary state first. Shared border postcodes (such as `2618`, `2620`, and `0872`)
    /// return multiple states. Returns an empty slice when outside official Australia Post ranges.
    #[must_use]
    pub const fn states_for_postcode_number(number: u16) -> &'static [Self] {
        match number {
            // Shared border postcodes
            872 => BORDER_NT_SA_WA,
            2406 => BORDER_NSW_QLD,
            2540 | 2620 => BORDER_NSW_ACT,
            2611 | 2618 => BORDER_ACT_NSW,
            3644 | 3691 | 3707 => BORDER_VIC_NSW,
            4375 | 4377 | 4380 | 4383 | 4385 => BORDER_QLD_NSW,
            4825 => BORDER_QLD_NT,
            // Standard and LVR/PO Box range allocations
            200..=299 | 2600..=2617 | 2900..=2920 => ONLY_ACT,
            800..=999 => ONLY_NT,
            1000..=2599 | 2619..=2899 | 2921..=2999 => ONLY_NSW,
            3000..=3999 | 8000..=8999 => ONLY_VIC,
            4000..=4999 | 9000..=9999 => ONLY_QLD,
            5000..=5999 => ONLY_SA,
            6000..=6999 => ONLY_WA,
            7000..=7999 => ONLY_TAS,
            _ => &[],
        }
    }

    /// Returns all states/territories associated with a 4-digit postcode string, or an empty
    /// slice when the postcode is invalid.
    #[must_use]
    pub fn states_for_postcode(postcode: &str) -> &'static [Self] {
        AuPostcode::parse(postcode)
            .map(AuPostcode::states)
            .unwrap_or(&[])
    }

    /// Returns `true` if the numeric postcode value belongs to this state or territory's
    /// official Australia Post allocation (including shared border postcodes and LVR/PO Box ranges).
    #[must_use]
    pub fn contains_postcode_number(self, number: u16) -> bool {
        Self::states_for_postcode_number(number).contains(&self)
    }

    /// Returns `true` when the given 4-digit postcode string belongs to this state or territory.
    #[must_use]
    pub fn contains_postcode(self, postcode: &str) -> bool {
        AuPostcode::parse(postcode).is_ok_and(|parsed| parsed.belongs_to_state(self))
    }

    /// Resolves the primary Australian state or territory for a 4-digit postcode string.
    ///
    /// For shared border postcodes (such as `2618`, `2620`, or `0872`), use
    /// [`Self::states_for_postcode`] or [`AuPostcode::belongs_to_state`] to inspect all valid states.
    #[must_use]
    pub fn from_postcode(postcode: &str) -> Option<Self> {
        AuPostcode::parse(postcode).ok().map(AuPostcode::state)
    }

    /// Resolves the primary Australian state or territory for a numeric postcode value.
    #[must_use]
    pub const fn from_postcode_number(number: u16) -> Option<Self> {
        match Self::states_for_postcode_number(number) {
            [primary, ..] => Some(*primary),
            [] => None,
        }
    }
}

impl fmt::Display for AuState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for AuState {
    type Err = AuStateError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let normalized = input.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "nsw" | "new south wales" => Ok(Self::Nsw),
            "vic" | "victoria" => Ok(Self::Vic),
            "qld" | "queensland" => Ok(Self::Qld),
            "wa" | "western australia" => Ok(Self::Wa),
            "sa" | "south australia" => Ok(Self::Sa),
            "tas" | "tasmania" => Ok(Self::Tas),
            "act" | "australian capital territory" => Ok(Self::Act),
            "nt" | "northern territory" => Ok(Self::Nt),
            _ => Err(AuStateError(input.to_owned())),
        }
    }
}

/// Errors returned when parsing an Australian 4-digit postcode.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AuPostcodeError {
    /// The input was not exactly 4 ASCII digits.
    #[error("Australian postcode must be exactly 4 digits.")]
    InvalidFormat,
    /// The 4-digit value does not belong to any official Australia Post range.
    #[error("Postcode `{0}` is outside official Australian postcode ranges.")]
    OutOfRange(String),
}

/// A validated 4-digit Australian postcode (preserving leading zeros, such as `"0800"`).
///
/// Validates format and official Australia Post state range allocations (including shared
/// border postcodes and LVR/PO Box ranges) rather than live individual delivery-point assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuPostcode {
    number: u16,
    states: &'static [AuState],
}

impl AuPostcode {
    /// Parses and validates a 4-digit Australian postcode string.
    ///
    /// Leading and trailing whitespace is trimmed, and leading zeros are required (so
    /// `"0800"` is valid for Darwin, while `"800"` is rejected).
    ///
    /// # Errors
    ///
    /// Returns [`AuPostcodeError`] if the string is not 4 ASCII digits or falls outside
    /// official Australia Post postcode range allocations.
    pub fn parse(input: &str) -> Result<Self, AuPostcodeError> {
        let trimmed = input.trim();
        if trimmed.len() != 4 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AuPostcodeError::InvalidFormat);
        }

        let number: u16 = trimmed
            .parse()
            .map_err(|_| AuPostcodeError::InvalidFormat)?;
        let states = AuState::states_for_postcode_number(number);
        if states.is_empty() {
            return Err(AuPostcodeError::OutOfRange(trimmed.to_owned()));
        }

        Ok(Self { number, states })
    }

    /// Returns the numeric value of the postcode (for example, `800` for `"0800"`).
    #[must_use]
    pub const fn number(self) -> u16 {
        self.number
    }

    /// Returns the 4-digit zero-padded postcode string (for example, `"0800"`).
    #[must_use]
    pub fn formatted(self) -> String {
        format!("{:04}", self.number)
    }

    /// Returns the primary Australian state or territory for this postcode.
    ///
    /// For shared border postcodes (such as `2618`, `2620`, or `0872`), use [`Self::states`]
    /// or [`Self::belongs_to_state`].
    #[must_use]
    pub const fn state(self) -> AuState {
        self.states[0]
    }

    /// Returns all states/territories valid for this postcode (primary state first).
    #[must_use]
    pub const fn states(self) -> &'static [AuState] {
        self.states
    }

    /// Returns `true` when this postcode is valid for `state`, including shared border postcodes.
    #[must_use]
    pub fn belongs_to_state(self, state: AuState) -> bool {
        self.states.contains(&state)
    }
}

impl fmt::Display for AuPostcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}", self.number)
    }
}

impl FromStr for AuPostcode {
    type Err = AuPostcodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Serialize for AuPostcode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.formatted())
    }
}

impl<'de> Deserialize<'de> for AuPostcode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Returns `true` when the input is a valid 4-digit Australian postcode.
#[must_use]
pub fn is_valid_postcode(input: &str) -> bool {
    AuPostcode::parse(input).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every postcode that Australia Post lists in more than one state, with a locality for each
    /// second state. Checked on auspost.com.au on 22 December 2026.
    const SHARED: [(u16, &[AuState]); 15] = [
        // Alice Springs area NT, Amata SA, Warakurna WA
        (872, &[AuState::Nt, AuState::Sa, AuState::Wa]),
        // Mungindi, on both sides of the border
        (2406, &[AuState::Nsw, AuState::Qld]),
        // Jervis Bay, addressed as ACT
        (2540, &[AuState::Nsw, AuState::Act]),
        // Uriarra NSW
        (2611, &[AuState::Act, AuState::Nsw]),
        // Wallaroo NSW
        (2618, &[AuState::Act, AuState::Nsw]),
        // Hume ACT
        (2620, &[AuState::Nsw, AuState::Act]),
        // Barooga NSW
        (3644, &[AuState::Vic, AuState::Nsw]),
        // Lake Hume Village NSW
        (3691, &[AuState::Vic, AuState::Nsw]),
        // Bringenbrong NSW
        (3707, &[AuState::Vic, AuState::Nsw]),
        // Cottonvale NSW
        (4375, &[AuState::Qld, AuState::Nsw]),
        // Maryland NSW
        (4377, &[AuState::Qld, AuState::Nsw]),
        // Amosfield NSW
        (4380, &[AuState::Qld, AuState::Nsw]),
        // Jennings NSW
        (4383, &[AuState::Qld, AuState::Nsw]),
        // Texas and Camp Creek NSW
        (4385, &[AuState::Qld, AuState::Nsw]),
        // Alpurrurulam NT
        (4825, &[AuState::Qld, AuState::Nt]),
    ];

    #[test]
    fn shares_exactly_the_postcodes_australia_post_shares() {
        let ours: Vec<(u16, &[AuState])> = (0..=9999)
            .map(|number| (number, AuState::states_for_postcode_number(number)))
            .filter(|(_, states)| states.len() > 1)
            .collect();
        assert_eq!(ours, SHARED);
    }

    #[test]
    fn keeps_victorian_river_towns_in_one_state() {
        // Older lists put Paringi in 3500, Murray Downs in 3585 and Mallan in 3586. Australia
        // Post now lists them in New South Wales as 2738, 2734 and 2734.
        for (old, new) in [("3500", "2738"), ("3585", "2734"), ("3586", "2734")] {
            assert_eq!(AuState::states_for_postcode(old), &[AuState::Vic]);
            assert_eq!(AuState::states_for_postcode(new), &[AuState::Nsw]);
        }
    }

    #[test]
    fn resolves_states_and_timezones() {
        assert_eq!("vic".parse::<AuState>().unwrap(), AuState::Vic);
        assert_eq!("Victoria".parse::<AuState>().unwrap(), AuState::Vic);
        assert_eq!(AuState::Vic.code(), "VIC");
        assert_eq!(AuState::Vic.iana_timezone(), "Australia/Melbourne");
        assert_eq!(AuState::Nsw.iana_timezone(), "Australia/Sydney");
        assert_eq!(AuState::Qld.iana_timezone(), "Australia/Brisbane");
        assert_eq!(AuState::Wa.iana_timezone(), "Australia/Perth");
        assert_eq!(AuState::Sa.iana_timezone(), "Australia/Adelaide");
        assert_eq!(AuState::Tas.iana_timezone(), "Australia/Hobart");
        assert_eq!(AuState::Act.iana_timezone(), "Australia/Sydney");
        assert_eq!(AuState::Nt.iana_timezone(), "Australia/Darwin");
        assert!("NZ".parse::<AuState>().is_err());
    }

    #[test]
    fn validates_postcodes_and_shared_border_allocations() {
        let melbourne = AuPostcode::parse("3000").unwrap();
        assert_eq!(melbourne.state(), AuState::Vic);
        assert_eq!(melbourne.states(), &[AuState::Vic]);
        assert!(melbourne.belongs_to_state(AuState::Vic));
        assert!(!melbourne.belongs_to_state(AuState::Nsw));
        assert_eq!(melbourne.formatted(), "3000");

        let darwin = AuPostcode::parse("0800").unwrap();
        assert_eq!(darwin.state(), AuState::Nt);
        assert_eq!(darwin.formatted(), "0800");
        assert_eq!(darwin.number(), 800);

        // Shared border postcodes: 2618 (ACT/NSW), 2620 (NSW/ACT), 0872 (NT/SA/WA), 2611, 2540, 3644
        let hall = AuPostcode::parse("2618").unwrap();
        assert_eq!(hall.states(), &[AuState::Act, AuState::Nsw]);
        assert!(hall.belongs_to_state(AuState::Act));
        assert!(hall.belongs_to_state(AuState::Nsw));
        assert!(AuState::Act.contains_postcode("2618"));
        assert!(AuState::Nsw.contains_postcode("2618"));

        let queanbeyan = AuPostcode::parse("2620").unwrap();
        assert_eq!(queanbeyan.states(), &[AuState::Nsw, AuState::Act]);
        assert!(queanbeyan.belongs_to_state(AuState::Nsw));
        assert!(queanbeyan.belongs_to_state(AuState::Act));

        let central = AuPostcode::parse("0872").unwrap();
        assert_eq!(central.states(), &[AuState::Nt, AuState::Sa, AuState::Wa]);
        assert!(central.belongs_to_state(AuState::Nt));
        assert!(central.belongs_to_state(AuState::Sa));
        assert!(central.belongs_to_state(AuState::Wa));
        assert!(!central.belongs_to_state(AuState::Qld));

        assert!(
            AuPostcode::parse("2611")
                .unwrap()
                .belongs_to_state(AuState::Nsw)
        );
        assert!(
            AuPostcode::parse("2540")
                .unwrap()
                .belongs_to_state(AuState::Act)
        );
        assert!(
            AuPostcode::parse("3644")
                .unwrap()
                .belongs_to_state(AuState::Nsw)
        );

        // Additional Australia Post border postcodes: 3691 (VIC/NSW), 4375 & 4380 (QLD/NSW)
        let wodonga_border = AuPostcode::parse("3691").unwrap();
        assert_eq!(wodonga_border.states(), &[AuState::Vic, AuState::Nsw]);
        assert!(wodonga_border.belongs_to_state(AuState::Vic));
        assert!(wodonga_border.belongs_to_state(AuState::Nsw));

        for code in ["4375", "4380"] {
            let parsed = AuPostcode::parse(code).unwrap();
            assert_eq!(parsed.states(), &[AuState::Qld, AuState::Nsw]);
            assert!(parsed.belongs_to_state(AuState::Qld));
            assert!(parsed.belongs_to_state(AuState::Nsw));
        }

        // 2717 (Dareton/Buronga) is NSW-only per Australia Post (must reject VIC)
        let dareton = AuPostcode::parse("2717").unwrap();
        assert_eq!(dareton.states(), &[AuState::Nsw]);
        assert!(dareton.belongs_to_state(AuState::Nsw));
        assert!(!dareton.belongs_to_state(AuState::Vic));
        assert!(!AuState::Vic.contains_postcode("2717"));

        // Standard ACT vs NSW boundary checks
        assert_eq!(AuState::from_postcode("0200"), Some(AuState::Act));
        assert_eq!(AuState::from_postcode("2600"), Some(AuState::Act));
        assert_eq!(AuState::from_postcode("2619"), Some(AuState::Nsw));
        assert_eq!(AuState::from_postcode("2900"), Some(AuState::Act));
        assert_eq!(AuState::from_postcode("2920"), Some(AuState::Act));
        assert_eq!(AuState::from_postcode("2921"), Some(AuState::Nsw));

        // LVR / PO Box ranges
        assert_eq!(AuState::from_postcode("8001"), Some(AuState::Vic));
        assert_eq!(AuState::from_postcode("9000"), Some(AuState::Qld));
        assert_eq!(AuState::from_postcode("1001"), Some(AuState::Nsw));

        // Invalid postcodes
        assert_eq!(
            AuPostcode::parse("800"),
            Err(AuPostcodeError::InvalidFormat)
        );
        assert_eq!(
            AuPostcode::parse("300A"),
            Err(AuPostcodeError::InvalidFormat)
        );
        assert_eq!(
            AuPostcode::parse("0000"),
            Err(AuPostcodeError::OutOfRange("0000".to_owned()))
        );
        assert_eq!(
            AuPostcode::parse("0500"),
            Err(AuPostcodeError::OutOfRange("0500".to_owned()))
        );
        assert!(!is_valid_postcode("0799"));
    }
}
