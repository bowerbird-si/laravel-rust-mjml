//! Compile MJML or render a transactional email from escaped text and validated links.
//!
//! ```
//! let email = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received")
//!     .with_cta("View receipt", "https://example.com/receipts/42")
//!     .render()?;
//! assert!(email.html.contains("Payment received"));
//! # Ok::<(), laravel_rust_mjml::MjmlError>(())
//! ```
//!
//! Raw MJML and extra CSS are template source. Use [`EmailTemplate`] to insert
//! untrusted text and links into a transactional email.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod compiler;
mod error;
#[cfg(feature = "laravel")]
mod mail;
mod template;

pub use compiler::{
    DEFAULT_MAX_INPUT_BYTES, DEFAULT_MAX_OUTPUT_BYTES, MjmlCompiler, MjmlCompilerBuilder, compile,
};
pub use error::MjmlError;
pub use laravel_rust_mail_css_inliner_core::{InlinerOptions, LinkPolicy};
#[cfg(feature = "laravel")]
pub use mail::MjmlMailable;
pub use template::{EmailTemplate, EmailTheme, RenderedEmail};

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_mjml::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
