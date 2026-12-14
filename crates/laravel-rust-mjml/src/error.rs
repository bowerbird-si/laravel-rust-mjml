/// An error validating configuration or compiling an email.
///
/// ```
/// use laravel_rust_mjml::{MjmlCompiler, MjmlError};
///
/// assert!(matches!(
///     MjmlCompiler::builder().with_max_output_bytes(0),
///     Err(MjmlError::InvalidLimit)
/// ));
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MjmlError {
    /// An MJML document or registered partial exceeded the input byte limit.
    #[error("MJML input is {size} bytes, exceeding the {max_bytes}-byte limit")]
    InputTooLarge {
        /// Measured input size in bytes.
        size: usize,
        /// Configured input limit in bytes.
        max_bytes: usize,
    },
    /// The rendered HTML exceeded the output byte limit.
    #[error("HTML output is {size} bytes, exceeding the {max_bytes}-byte limit")]
    OutputTooLarge {
        /// Measured output size in bytes.
        size: usize,
        /// Configured output limit in bytes.
        max_bytes: usize,
    },
    /// A byte limit was set to zero.
    #[error("byte limits must be greater than zero")]
    InvalidLimit,
    /// A theme color was neither `#RGB` nor `#RRGGBB`.
    #[error("invalid hex color {0:?}")]
    InvalidColor(String),
    /// A CTA URL or social icon origin failed validation.
    #[error("invalid {0}")]
    InvalidUrl(&'static str),
    /// A partial name was empty, contained a control character, or traversed a parent directory.
    #[error("invalid MJML partial name")]
    InvalidPartialName,
    /// The MJML parser rejected the document or one of its includes.
    #[error("could not parse MJML: {0}")]
    Parse(String),
    /// The MJML renderer could not produce HTML.
    #[error("could not render MJML: {0}")]
    Render(String),
    /// The CSS inliner rejected the HTML or CSS, including when it stops at its output limit.
    #[error("could not inline email CSS: {0}")]
    CssInline(#[from] laravel_rust_mail_css_inliner_core::Error),
}
