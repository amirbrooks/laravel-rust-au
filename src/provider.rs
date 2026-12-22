//! Service provider and configuration section for `laravel-rust-au`.

use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::state::AuState;

/// Configuration section for Australian compliance defaults.
#[derive(Debug, Clone, Section)]
pub struct AuConfig {
    /// Optional default Australian state or territory (for example, `VIC` or `NSW`).
    #[env("AU_DEFAULT_STATE")]
    pub default_state: Option<AuState>,
    /// Statutory GST rate in basis points (`1000` equals 10.00%).
    #[env("AU_GST_RATE_BPS", default = 1000)]
    pub gst_rate_bps: u32,
}

/// Service provider registering [`AuConfig`] defaults for Laravel for Rust applications.
#[derive(Debug, Clone, Copy, Default)]
pub struct AuServiceProvider;

impl ServiceProvider for AuServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, _app: &mut Registrar) {}
}
