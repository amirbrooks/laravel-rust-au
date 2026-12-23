# laravel-rust-au

Australian business checks for [Laravel for Rust](https://crates.io/crates/laravel-rust) 0.5: ABNs, ACNs, BSBs, GST, states and postcodes.

It checks that a number is well formed. It doesn't look anything up online, so it can't tell you whether an ABN is active, a BSB is still in use, or a postcode within a state's range has been given to a town.

This is an independent package. It isn't made or endorsed by the Laravel team.

## What it covers

| Item | What you get |
| --- | --- |
| ABN | The official 11-digit check, plus `XX XXX XXX XXX` formatting |
| ACN | The official 9-digit check, plus `XXX XXX XXX` formatting |
| BSB | A 6-digit check, `XXX-XXX` formatting, and the bank name for the larger banks |
| GST | Whole-cent sums with no floating point. Half a cent rounds away from zero by default, with half-even rounding if you ask for it |
| States | All eight, with short codes, full names and time zones |
| Postcodes | The four-digit format and which state a postcode belongs to, including the 15 that Australia Post uses in more than one state |
| Form rules | `AbnRule`, `AcnRule`, `BsbRule`, `AuStateRule` and `AuPostcodeRule`, including one that checks the postcode against the state field |

## Installation

You need Rust 1.99 or later and Laravel for Rust 0.5.

```sh
cargo add laravel-rust-au
```

Then register `AuServiceProvider` in `src/app.rs`:

```rust
use laravel::Application;
use laravel_rust_au::AuServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(AuServiceProvider);
    });
```

## Usage

### Check and format a number

```rust
use laravel_rust_au::{format_abn, is_valid_abn, Bsb};

assert!(is_valid_abn("51824753556"));
assert_eq!(format_abn("51824753556").unwrap(), "51 824 753 556");

let bsb = Bsb::parse("063 000").unwrap();
assert_eq!(bsb.formatted(), "063-000");
assert_eq!(bsb.bank_name(), Some("Commonwealth Bank of Australia (CBA)"));
```

### Rules for a form

```rust
use laravel::prelude::*;
use laravel_rust_au::{AbnRule, AcnRule, AuPostcodeRule, AuStateRule, BsbRule};

#[laravel::input]
#[validate(anyone)]
pub struct OnboardingForm {
    #[validate(required, AbnRule)]
    pub abn: String,
    #[validate(AcnRule)]
    pub acn: Option<String>,
    #[validate(required, BsbRule)]
    pub bsb: String,
    #[validate(required, AuStateRule)]
    pub state: String,
    #[validate(required, AuPostcodeRule::matching_state_field("state"))]
    pub postcode: String,
}
```

### GST to the cent

```rust
use laravel_rust_au::{GstBreakdown, RoundingMode};

let from_ex = GstBreakdown::from_ex_gst(10_000); // $100.00 ex GST
assert_eq!(from_ex.gst_cents(), 1_000);          // $10.00 GST
assert_eq!(from_ex.inc_gst_cents(), 11_000);     // $110.00 inc GST

// Default ATO half-away-from-zero rounding on 10.5c tie -> 11c
assert_eq!(GstBreakdown::from_ex_gst(105).gst_cents(), 11);
// Explicit half-even (banker's rounding) on 10.5c tie -> 10c
assert_eq!(
    GstBreakdown::from_ex_gst_with_rounding(105, RoundingMode::HalfEven).gst_cents(),
    10
);

let from_inc = GstBreakdown::from_inc_gst(1_000); // $10.00 inc GST
assert_eq!(from_inc.gst_cents(), 91);             // $0.91 GST (1/11th)
assert_eq!(from_inc.ex_gst_cents(), 909);         // $9.09 ex GST
```

### Configuration

`AuServiceProvider` reads these two optional settings into `AuConfig`, for your own code to use. The GST sums above always use 10%, whatever the rate is set to:

| Variable | Default | Description |
| --- | --- | --- |
| `AU_DEFAULT_STATE` | unset | Default Australian state/territory (`NSW`, `VIC`, `QLD`, `WA`, `SA`, `TAS`, `ACT`, `NT`) |
| `AU_GST_RATE_BPS` | `1000` | Statutory GST rate in basis points (`1000` = 10.00%) |

## Where the data comes from

- **Shared postcodes:** Australia Post's own postcode search, checked on 22 December 2026. Norfolk Island counts as NSW, and Christmas Island and the Cocos (Keeling) Islands as WA, the way Australia Post addresses them.
- **Bank prefixes:** AusPayNet's "Key to abbreviations and BSB numbers", checked on 22 December 2026.

Found a wrong postcode or bank? Open an issue with the number, what you expected, and a link to the Australia Post or AusPayNet page that shows it.

## Supported versions

| laravel-rust-au | Laravel for Rust | Rust |
| --- | --- | --- |
| 0.1 | 0.5 | 1.99 or later |

## Tests

```sh
cargo test --locked
```

## Licence

MIT
