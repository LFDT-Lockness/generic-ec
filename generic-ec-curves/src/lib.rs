//! # Elliptic curves
//!
//! This crate contains elliptic curves supported out-of-box by [`generic-ec` crate].
//! Refer to its documentation to learn more.
//!
//! [`generic-ec` crate]: https://docs.rs/generic-ec

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(missing_docs)]
#![no_std]

#[cfg(docsrs)]
pub mod __docs;

// Not every curve uses every helper in `utils`, so dead-code lints are only meaningful
// when all curves are enabled (as in CI's all-features check). Silence them otherwise.
#[cfg_attr(
    not(all(
        feature = "ed25519",
        feature = "ed448",
        feature = "secp256k1",
        feature = "secp256r1",
        feature = "secp384r1",
        feature = "secp521r1",
        feature = "stark",
    )),
    allow(dead_code)
)]
mod utils;

#[cfg(feature = "ed25519")]
pub mod ed25519;
#[cfg(feature = "ed448")]
pub mod ed448;
#[cfg(feature = "rust-crypto")]
pub mod rust_crypto;

#[cfg(feature = "secp256k1")]
pub use rust_crypto::Secp256k1;

#[cfg(feature = "secp256r1")]
pub use rust_crypto::Secp256r1;

#[cfg(feature = "secp384r1")]
pub use rust_crypto::Secp384r1;

#[cfg(feature = "secp521r1")]
pub use rust_crypto::Secp521r1;

#[cfg(feature = "stark")]
pub use rust_crypto::Stark;

#[cfg(feature = "ed25519")]
pub use ed25519::Ed25519;

#[cfg(feature = "ed448")]
pub use ed448::Ed448;
