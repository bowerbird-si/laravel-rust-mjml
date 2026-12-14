use std::cell::Cell;
use std::collections::HashMap;
use std::io::ErrorKind;
use std::sync::Arc;

#[cfg(feature = "laravel")]
use laravel_rust_mail_css_inliner::CssInliner;
#[cfg(not(feature = "laravel"))]
use laravel_rust_mail_css_inliner_core::CssInliner;
use mrml::prelude::parser::{
    ParserOptions,
    loader::{IncludeLoader, IncludeLoaderError},
    memory_loader::MemoryIncludeLoader,
};
use mrml::prelude::render::RenderOptions;
use url::Url;

use crate::{InlinerOptions, LinkPolicy, MjmlError};

/// Default size limit for MJML input and each registered partial (512 KiB).
pub const DEFAULT_MAX_INPUT_BYTES: usize = 512 * 1024;

/// Default size limit for rendered HTML, before and after CSS inlining (2 MiB).
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

/// Compile a raw MJML document with the default compiler.
///
/// ```
/// let html = laravel_rust_mjml::compile("<mjml><mj-body /></mjml>")?;
/// assert!(html.contains("<body"));
/// # Ok::<(), laravel_rust_mjml::MjmlError>(())
/// ```
///
/// # Errors
///
/// Returns an error if parsing, rendering, CSS inlining, or a size check fails.
pub fn compile(mjml: &str) -> Result<String, MjmlError> {
    MjmlCompiler::new().compile(mjml)
}

/// Reusable MJML compiler. The defaults inline CSS and load no external files.
///
/// ```
/// let compiler = laravel_rust_mjml::MjmlCompiler::new();
/// let html = compiler.compile("<mjml><mj-body /></mjml>")?;
/// # Ok::<(), laravel_rust_mjml::MjmlError>(())
/// ```
#[derive(Clone, Debug)]
pub struct MjmlCompiler {
    max_input_bytes: usize,
    max_output_bytes: usize,
    inliner: Option<(InlinerOptions, String)>,
    partials: Arc<MemoryIncludeLoader>,
    disable_comments: bool,
    social_icon_origin: Option<String>,
}

impl Default for MjmlCompiler {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            inliner: Some((default_inliner_options(), String::new())),
            partials: Arc::default(),
            disable_comments: false,
            social_icon_origin: None,
        }
    }
}

impl MjmlCompiler {
    /// Create a compiler with the default configuration.
    ///
    /// ```
    /// let compiler = laravel_rust_mjml::MjmlCompiler::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Start configuring a compiler.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder();
    /// ```
    pub fn builder() -> MjmlCompilerBuilder {
        MjmlCompilerBuilder::default()
    }

    /// Compile raw MJML into HTML.
    ///
    /// ```
    /// let compiler = laravel_rust_mjml::MjmlCompiler::new();
    /// assert!(compiler.compile("<mjml><mj-body /></mjml>")?.contains("<body"));
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if parsing, rendering, CSS inlining, or a size check fails.
    pub fn compile(&self, mjml: &str) -> Result<String, MjmlError> {
        check_input_size(mjml, self.max_input_bytes)?;
        if !has_closed_conditional_comments(mjml) {
            return Err(MjmlError::Parse("malformed conditional comment".into()));
        }

        let parse_options = if self.partials.0.is_empty() {
            ParserOptions::default()
        } else {
            ParserOptions {
                include_loader: Box::new(BoundedIncludes {
                    loader: Arc::clone(&self.partials),
                    remaining: Cell::new(self.max_input_bytes),
                }),
            }
        };
        let root = mrml::parse_with_options(mjml, &parse_options)
            .map_err(|error| MjmlError::Parse(error.to_string()))?;
        let render_options = RenderOptions {
            disable_comments: self.disable_comments,
            social_icon_origin: self.social_icon_origin.clone().map(Into::into),
            ..RenderOptions::default()
        };
        let html = root
            .element
            .render(&render_options)
            .map_err(|error| MjmlError::Render(error.to_string()))?;
        let html = self.check_output_size(html)?;

        if let Some((options, css)) = &self.inliner {
            let inliner = CssInliner::builder()
                .options(options.clone())
                .max_output_bytes(self.max_output_bytes)
                .build()?;
            return self.check_output_size(inliner.inline_with_css(&html, css)?);
        }

        Ok(html)
    }

    fn check_output_size(&self, html: String) -> Result<String, MjmlError> {
        let size = html.len();
        if size > self.max_output_bytes {
            return Err(MjmlError::OutputTooLarge {
                size,
                max_bytes: self.max_output_bytes,
            });
        }
        Ok(html)
    }
}

/// Configure CSS inlining, in-memory partials, rendering, and size limits.
///
/// ```
/// let compiler = laravel_rust_mjml::MjmlCompiler::builder().with_inline_css(false).build()?;
/// # Ok::<(), laravel_rust_mjml::MjmlError>(())
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct MjmlCompilerBuilder {
    max_input_bytes: usize,
    max_output_bytes: usize,
    inline_css: bool,
    inliner_options: InlinerOptions,
    css: String,
    partials: HashMap<String, String>,
    disable_comments: bool,
    social_icon_origin: Option<String>,
}

impl Default for MjmlCompilerBuilder {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            inline_css: true,
            inliner_options: default_inliner_options(),
            css: String::new(),
            partials: HashMap::new(),
            disable_comments: false,
            social_icon_origin: None,
        }
    }
}

impl MjmlCompilerBuilder {
    /// Enable or disable CSS inlining. Enabled by default.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder().with_inline_css(false);
    /// ```
    pub fn with_inline_css(mut self, enabled: bool) -> Self {
        self.inline_css = enabled;
        self
    }

    /// Append CSS to apply when inlining is enabled.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder().with_css(".total { color: red }");
    /// ```
    pub fn with_css(mut self, css: impl Into<String>) -> Self {
        if !self.css.is_empty() {
            self.css.push('\n');
        }
        self.css.push_str(&css.into());
        self
    }

    /// Set CSS inliner options, including the stylesheet link policy.
    ///
    /// The compiler's HTML output limit also governs the inliner's output.
    ///
    /// ```
    /// use laravel_rust_mjml::{InlinerOptions, LinkPolicy, MjmlCompiler};
    ///
    /// let mut options = InlinerOptions::default();
    /// options.link_policy = LinkPolicy::Ignore;
    /// options.keep_style_tags = false;
    /// let builder = MjmlCompiler::builder().with_inliner_options(options);
    /// ```
    pub fn with_inliner_options(mut self, options: InlinerOptions) -> Self {
        self.inliner_options = options;
        self
    }

    /// Register or replace a partial by its exact include name.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder()
    ///     .with_partial("details.mjml", "<mj-text>Details</mj-text>")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for an empty name, control character, parent directory
    /// segment, or a partial larger than the current input limit.
    pub fn with_partial(
        mut self,
        name: impl Into<String>,
        mjml: impl Into<String>,
    ) -> Result<Self, MjmlError> {
        let name = name.into();
        if name.trim().is_empty()
            || name.chars().any(char::is_control)
            || name.split(['/', '\\']).any(|segment| segment == "..")
        {
            return Err(MjmlError::InvalidPartialName);
        }
        let mjml = mjml.into();
        check_input_size(&mjml, self.max_input_bytes)?;
        self.partials.insert(name, mjml);
        Ok(self)
    }

    /// Control whether the MJML renderer omits template comments.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder().with_disable_comments(true);
    /// ```
    pub fn with_disable_comments(mut self, disable: bool) -> Self {
        self.disable_comments = disable;
        self
    }

    /// Set the HTTPS origin used to construct social icon URLs.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder()
    ///     .with_social_icon_origin("https://example.com")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for a malformed origin, or one with a path other than
    /// `/`, userinfo, a query, a fragment, whitespace, or control characters.
    pub fn with_social_icon_origin(mut self, origin: &str) -> Result<Self, MjmlError> {
        const INVALID: MjmlError = MjmlError::InvalidUrl("social icon origin");
        let authority = origin.strip_prefix("https://").ok_or(INVALID)?;
        let authority = authority.strip_suffix('/').unwrap_or(authority);
        if authority.contains(['/', '\\', '@', '?', '#'])
            || authority.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(INVALID);
        }
        let url = Url::parse(origin).map_err(|_| INVALID)?;
        self.social_icon_origin = Some(url.to_string());
        Ok(self)
    }

    /// Set the byte limit for the input document and for partials.
    ///
    /// Every include resolution counts toward a separate budget of the same
    /// size. Repeated includes count separately, even for an empty partial.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder().with_max_input_bytes(4096)?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for zero or if an already registered partial exceeds
    /// the new limit.
    pub fn with_max_input_bytes(mut self, max_bytes: usize) -> Result<Self, MjmlError> {
        if max_bytes == 0 {
            return Err(MjmlError::InvalidLimit);
        }
        for partial in self.partials.values() {
            check_input_size(partial, max_bytes)?;
        }
        self.max_input_bytes = max_bytes;
        Ok(self)
    }

    /// Set the byte limit for rendered HTML, before and after inlining.
    ///
    /// ```
    /// let builder = laravel_rust_mjml::MjmlCompiler::builder().with_max_output_bytes(65_536)?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for zero.
    pub fn with_max_output_bytes(mut self, max_bytes: usize) -> Result<Self, MjmlError> {
        if max_bytes == 0 {
            return Err(MjmlError::InvalidLimit);
        }
        self.max_output_bytes = max_bytes;
        Ok(self)
    }

    /// Build a reusable compiler.
    ///
    /// ```
    /// let compiler = laravel_rust_mjml::MjmlCompiler::builder().build()?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    pub fn build(self) -> Result<MjmlCompiler, MjmlError> {
        Ok(MjmlCompiler {
            max_input_bytes: self.max_input_bytes,
            max_output_bytes: self.max_output_bytes,
            inliner: self.inline_css.then_some((self.inliner_options, self.css)),
            partials: Arc::new(self.partials.into()),
            disable_comments: self.disable_comments,
            social_icon_origin: self.social_icon_origin,
        })
    }
}

fn default_inliner_options() -> InlinerOptions {
    let mut options = InlinerOptions::default();
    options.link_policy = LinkPolicy::Ignore;
    options
}

fn check_input_size(input: &str, max_bytes: usize) -> Result<(), MjmlError> {
    let size = input.len();
    if size > max_bytes {
        return Err(MjmlError::InputTooLarge { size, max_bytes });
    }
    Ok(())
}

#[derive(Debug)]
struct BoundedIncludes {
    loader: Arc<MemoryIncludeLoader>,
    remaining: Cell<usize>,
}

impl IncludeLoader for BoundedIncludes {
    fn resolve(&self, path: &str) -> Result<String, IncludeLoaderError> {
        let source = self.loader.resolve(path)?;
        let remaining = self
            .remaining
            .get()
            .checked_sub(source.len().max(1))
            .ok_or_else(|| {
                IncludeLoaderError::new(path, ErrorKind::InvalidData)
                    .with_message("expanded MJML partials exceed the input byte budget")
            })?;
        if !has_closed_conditional_comments(&source) {
            return Err(IncludeLoaderError::new(path, ErrorKind::InvalidData)
                .with_message("malformed conditional comment"));
        }
        self.remaining.set(remaining);
        Ok(source)
    }
}

// htmlparser 0.2.1 panics when a conditional comment ends before its delimiter
// or when the delimiter is malformed. Check its recognized prefixes before parsing.
fn has_closed_conditional_comments(mut source: &str) -> bool {
    while let Some((_, rest)) = source.split_once("<!") {
        source = rest;
        if ["--[if", "[if", "[endif", "--<![endif"]
            .iter()
            .any(|prefix| rest.starts_with(prefix))
        {
            let Some((_, suffix)) = rest.split_once(']') else {
                return false;
            };
            if !suffix.starts_with('>') && !suffix.starts_with("-->") {
                return false;
            }
            source = suffix;
        }
    }
    true
}
