//! Australian business, tax, banking, and compliance primitives for Laravel for Rust.
//!
//! This crate provides:
//!
//! - ATO 11-digit ABN parsing, validation, and formatting ([`Abn`])
//! - ASIC 9-digit ACN parsing, validation, and formatting ([`Acn`])
//! - 6-digit BSB parsing, formatting, and larger-bank lookup ([`Bsb`])
//! - Exact integer-cent GST calculations ([`GstBreakdown`]) with zero floating-point drift
//! - Australian states/territories, primary IANA timezones, and postcode ranges ([`AuState`], [`AuPostcode`])
//! - Native [`laravel::validation::ValidationRule`] implementations ([`AbnRule`], [`AcnRule`], [`BsbRule`], [`AuPostcodeRule`])
//! - A [`ServiceProvider`](laravel::foundation::ServiceProvider) ([`AuServiceProvider`])

#![forbid(unsafe_code)]

pub mod abn;
pub mod acn;
pub mod bsb;
pub mod gst;
pub mod provider;
pub mod state;
pub mod validation;

pub use self::abn::{Abn, AbnError, format_abn, is_valid_abn};
pub use self::acn::{Acn, AcnError, format_acn, is_valid_acn};
pub use self::bsb::{Bsb, BsbError, format_bsb, is_valid_bsb, lookup_bank_by_prefix};
pub use self::gst::{GstBreakdown, GstError, RoundingMode, format_aud};
pub use self::provider::{AuConfig, AuServiceProvider};
pub use self::state::{AuPostcode, AuPostcodeError, AuState, AuStateError, is_valid_postcode};
pub use self::validation::{
    AbnRule, AcnRule, AuPostcodeRule, AuStateFieldPostcodeRule, AuStatePostcodeRule, AuStateRule,
    BsbRule,
};

/// Compiles and runs the README examples with `cargo test`.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
