//! Pure-Rust SSH key auditing and post-quantum key generation.
//!
//! Key formats and hybrid post-quantum algorithms are handled by the RustCrypto
//! [`ssh-key`] crate: `ssh-mldsa44-ed25519` (ML-DSA-44 + Ed25519 composite,
//! draft-ietf-sshm-composite-sigs) and `ssh-mldsa87-p384`. No C or OpenSSL
//! linkage is required.
#![forbid(unsafe_code)]

pub mod audit;
pub mod keygen;

pub use audit::{AuditReport, KeyRecord, KeySource, RiskClass, scan_directory, scan_ssh_dir};
pub use keygen::{
    GeneratedKey, KeyAlgorithm, KeyPaths, derive_deterministic_key, generate_mnemonic,
    generate_random_key, mnemonic_to_seed, validate_mnemonic, write_key_pair,
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeyError {
    #[error("invalid mnemonic: {0}")]
    InvalidMnemonic(String),
    #[error("unknown key algorithm: {0}")]
    UnknownAlgorithm(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("SSH key error: {0}")]
    Ssh(#[from] ssh_key::Error),
    #[error("invalid key name: {0}")]
    InvalidName(String),
    #[error("refusing to overwrite existing key: {0}")]
    AlreadyExists(String),
    #[error("key generation failed: {0}")]
    Generation(String),
}
