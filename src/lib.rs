pub mod backends;
pub mod branding;
pub mod connections;
pub mod credentials;
pub mod database;
pub mod error;
pub mod i18n;
pub mod importers;
pub mod models;
pub mod proxmox;
pub mod services;
pub mod ui;

pub mod hyperv;

pub mod diagnostics;

/// Select the provider explicitly when transitive dependencies enable both ring and AWS-LC.
/// Call before starting TLS workers. Rustls retains any provider already installed by the host.
pub fn initialize_tls() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}
