//! Laravel validation rules for Australian business identifiers, banking details, states, and postcodes.

use laravel::validation::{Field, Message, RuleError, ValidationRule};

use crate::abn::Abn;
use crate::acn::Acn;
use crate::bsb::Bsb;
use crate::state::{AuPostcode, AuState};

/// Validates that a field contains a valid 11-digit Australian Business Number (ABN).
///
/// Accepts compact (`51824753556`), spaced (`51 824 753 556`), or hyphenated
/// (`51-824-753-556`) input.
#[derive(Debug, Clone, Copy, Default)]
pub struct AbnRule;

impl ValidationRule for AbnRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if Abn::parse(value).is_ok() => Ok(()),
            _ => Err(field
                .reject("The :attribute field must be a valid Australian Business Number (ABN).")),
        }
    }
}

/// Validates that a field contains a valid 9-digit Australian Company Number (ACN).
///
/// Accepts compact (`004085616`), spaced (`004 085 616`), or hyphenated
/// (`004-085-616`) input.
#[derive(Debug, Clone, Copy, Default)]
pub struct AcnRule;

impl ValidationRule for AcnRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if Acn::parse(value).is_ok() => Ok(()),
            _ => Err(field
                .reject("The :attribute field must be a valid Australian Company Number (ACN).")),
        }
    }
}

/// Validates that a field contains a valid 6-digit Australian BSB number.
///
/// Accepts compact (`063000`), spaced (`063 000`), or hyphenated (`063-000`) input.
#[derive(Debug, Clone, Copy, Default)]
pub struct BsbRule;

impl ValidationRule for BsbRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if Bsb::parse(value).is_ok() => Ok(()),
            _ => Err(field.reject("The :attribute field must be a valid Australian BSB.")),
        }
    }
}

/// Validates that a field contains a valid Australian state or mainland territory
/// (abbreviation such as `"VIC"` or full name such as `"Victoria"`, case-insensitive).
#[derive(Debug, Clone, Copy, Default)]
pub struct AuStateRule;

impl ValidationRule for AuStateRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if value.parse::<AuState>().is_ok() => Ok(()),
            _ => {
                Err(field
                    .reject("The :attribute field must be a valid Australian state or territory."))
            }
        }
    }
}

/// Validates that a field contains a valid 4-digit Australian postcode.
///
/// Use `AuPostcodeRule` directly to accept any valid Australian postcode,
/// [`AuPostcodeRule::for_state`] to require a specific state or territory, or
/// [`AuPostcodeRule::matching_state_field`] to check consistency with another input field.
#[derive(Debug, Clone, Copy, Default)]
pub struct AuPostcodeRule;

impl AuPostcodeRule {
    /// Creates a rule that accepts any valid 4-digit Australian postcode.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Creates a rule requiring the postcode to belong to a specific [`AuState`]
    /// (including shared border postcodes such as `2618`, `2620`, and `0872`).
    #[must_use]
    pub const fn for_state(state: AuState) -> AuStatePostcodeRule {
        AuStatePostcodeRule { state }
    }

    /// Creates a rule requiring the postcode to match the [`AuState`] supplied in another
    /// field of the same input struct (for example, `"state"`).
    ///
    /// Fails closed when the referenced state field is missing or not a valid Australian state.
    #[must_use]
    pub fn matching_state_field(state_field: impl Into<String>) -> AuStateFieldPostcodeRule {
        AuStateFieldPostcodeRule {
            state_field: state_field.into(),
        }
    }
}

impl ValidationRule for AuPostcodeRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if AuPostcode::parse(value).is_ok() => Ok(()),
            _ => Err(field.reject("The :attribute field must be a valid Australian postcode.")),
        }
    }
}

/// Validates that a field contains an Australian postcode belonging to a fixed [`AuState`].
#[derive(Debug, Clone, Copy)]
pub struct AuStatePostcodeRule {
    state: AuState,
}

impl ValidationRule for AuStatePostcodeRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field
            .value
            .and_then(|value| value.as_str())
            .and_then(|raw| AuPostcode::parse(raw).ok())
        {
            Some(postcode) if postcode.belongs_to_state(self.state) => Ok(()),
            _ => Err(field.reject(
                Message::new(
                    "The :attribute field must be a valid Australian postcode for :state.",
                )
                .with("state", self.state.code()),
            )),
        }
    }
}

/// Validates that a field contains an Australian postcode matching the state in another field.
///
/// Rejects the postcode if the referenced state field is missing or cannot be parsed as an
/// [`AuState`].
#[derive(Debug, Clone)]
pub struct AuStateFieldPostcodeRule {
    state_field: String,
}

impl ValidationRule for AuStateFieldPostcodeRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|value| value.as_str()) else {
            return Err(field.reject("The :attribute field must be a valid Australian postcode."));
        };

        let Ok(postcode) = AuPostcode::parse(raw) else {
            return Err(field.reject("The :attribute field must be a valid Australian postcode."));
        };

        let Some(state_str) = field
            .get(&self.state_field)
            .and_then(|value| value.as_str())
        else {
            return Err(field.reject(
                Message::new(
                    "The :attribute field requires a valid Australian state in :state_field.",
                )
                .with("state_field", self.state_field.as_str()),
            ));
        };

        let Ok(expected_state) = state_str.parse::<AuState>() else {
            return Err(field.reject(
                Message::new(
                    "The :attribute field requires a valid Australian state in :state_field.",
                )
                .with("state_field", self.state_field.as_str()),
            ));
        };

        if !postcode.belongs_to_state(expected_state) {
            return Err(field.reject(
                Message::new(
                    "The :attribute field must be a valid Australian postcode for :state.",
                )
                .with("state", expected_state.code()),
            ));
        }

        Ok(())
    }
}
