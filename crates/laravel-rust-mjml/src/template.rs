use std::fmt::Write as _;

use url::Url;

use crate::{MjmlCompiler, MjmlError};

/// Colors used by a transactional email.
///
/// ```
/// use laravel_rust_mjml::EmailTheme;
///
/// let theme = EmailTheme::default().accent("#036")?;
/// assert_eq!(theme.accent_hex(), "#036");
/// # Ok::<(), laravel_rust_mjml::MjmlError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmailTheme {
    background: String,
    surface: String,
    text: String,
    muted: String,
    accent: String,
    accent_text: String,
    border: String,
}

impl Default for EmailTheme {
    fn default() -> Self {
        Self {
            background: "#f8fafc".into(),
            surface: "#ffffff".into(),
            text: "#0f172a".into(),
            muted: "#475569".into(),
            accent: "#0f172a".into(),
            accent_text: "#ffffff".into(),
            border: "#e2e8f0".into(),
        }
    }
}

impl EmailTheme {
    /// Set the page background color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().background("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn background(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.background = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the page background color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().background_hex(), "#f8fafc");
    /// ```
    pub fn background_hex(&self) -> &str {
        &self.background
    }

    /// Set the content background color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().surface("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn surface(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.surface = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the content background color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().surface_hex(), "#ffffff");
    /// ```
    pub fn surface_hex(&self) -> &str {
        &self.surface
    }

    /// Set the body text color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().text("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn text(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.text = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the body text color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().text_hex(), "#0f172a");
    /// ```
    pub fn text_hex(&self) -> &str {
        &self.text
    }

    /// Set the footer text color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().muted("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn muted(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.muted = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the footer text color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().muted_hex(), "#475569");
    /// ```
    pub fn muted_hex(&self) -> &str {
        &self.muted
    }

    /// Set the button background color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().accent("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn accent(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.accent = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the button background color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().accent_hex(), "#0f172a");
    /// ```
    pub fn accent_hex(&self) -> &str {
        &self.accent
    }

    /// Set the button text color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().accent_text("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn accent_text(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.accent_text = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the button text color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().accent_text_hex(), "#ffffff");
    /// ```
    pub fn accent_text_hex(&self) -> &str {
        &self.accent_text
    }

    /// Set the divider color.
    ///
    /// ```
    /// let theme = laravel_rust_mjml::EmailTheme::default().border("#abc")?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error unless the value is a three- or six-digit hex color.
    pub fn border(mut self, color: impl Into<String>) -> Result<Self, MjmlError> {
        self.border = checked_color(color.into())?;
        Ok(self)
    }

    /// Return the divider color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_mjml::EmailTheme::default().border_hex(), "#e2e8f0");
    /// ```
    pub fn border_hex(&self) -> &str {
        &self.border
    }
}

fn checked_color(color: String) -> Result<String, MjmlError> {
    if let Some(hex) = color.strip_prefix('#')
        && matches!(hex.len(), 3 | 6)
        && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Ok(color);
    }
    Err(MjmlError::InvalidColor(color))
}

/// Transactional email with escaped text, an optional CTA, and an optional footer.
///
/// ```
/// let email = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received")
///     .with_paragraph("Your receipt is ready.")
///     .render()?;
/// # Ok::<(), laravel_rust_mjml::MjmlError>(())
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct EmailTemplate {
    subject: String,
    heading: String,
    preheader: Option<String>,
    paragraphs: Vec<String>,
    cta: Option<(String, String)>,
    footer: Option<String>,
    theme: EmailTheme,
}

impl EmailTemplate {
    /// Start an email with a subject and heading.
    ///
    /// ```
    /// let template = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received");
    /// ```
    pub fn new(subject: impl Into<String>, heading: impl Into<String>) -> Self {
        Self {
            subject: subject.into(),
            heading: heading.into(),
            preheader: None,
            paragraphs: Vec::new(),
            cta: None,
            footer: None,
            theme: EmailTheme::default(),
        }
    }

    /// Set preview text for the recipient's inbox.
    ///
    /// ```
    /// let template = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received")
    ///     .with_preheader("Your receipt is ready.");
    /// ```
    pub fn with_preheader(mut self, preheader: impl Into<String>) -> Self {
        self.preheader = Some(preheader.into());
        self
    }

    /// Append a plain-text paragraph.
    ///
    /// ```
    /// let template = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received")
    ///     .with_paragraph("Your receipt is ready.");
    /// ```
    pub fn with_paragraph(mut self, paragraph: impl Into<String>) -> Self {
        self.paragraphs.push(paragraph.into());
        self
    }

    /// Set a call-to-action button. Its absolute HTTP(S) URL is validated at render time.
    ///
    /// ```
    /// let template = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received")
    ///     .with_cta("View receipt", "https://example.com/receipts/42");
    /// ```
    pub fn with_cta(mut self, label: impl Into<String>, url: impl Into<String>) -> Self {
        self.cta = Some((label.into(), url.into()));
        self
    }

    /// Add footer text below a divider.
    ///
    /// ```
    /// let template = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received")
    ///     .with_footer("Keep this receipt for your records.");
    /// ```
    pub fn with_footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Set the email's colors.
    ///
    /// ```
    /// use laravel_rust_mjml::{EmailTemplate, EmailTheme};
    ///
    /// let template = EmailTemplate::new("Receipt", "Payment received")
    ///     .with_theme(EmailTheme::default().accent("#036")?);
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    pub fn with_theme(mut self, theme: EmailTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Produce MJML with XML-escaped text and attributes.
    ///
    /// ```
    /// let mjml = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received").to_mjml()?;
    /// assert!(mjml.starts_with("<mjml>"));
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if the CTA URL is invalid.
    pub fn to_mjml(&self) -> Result<String, MjmlError> {
        let cta = self
            .cta
            .as_ref()
            .map(|(label, url)| validate_cta_url(url).map(|()| (label, url)))
            .transpose()?;
        let theme = &self.theme;
        let mut mjml = format!(
            "<mjml><mj-head><mj-title>{}</mj-title>",
            escape_xml(&self.subject)
        );
        if let Some(preheader) = &self.preheader {
            let _ = write!(mjml, "<mj-preview>{}</mj-preview>", escape_xml(preheader));
        }
        let _ = write!(
            mjml,
            r#"<mj-style>.email-heading div {{ font-weight: bold; }}</mj-style></mj-head><mj-body background-color="{}"><mj-section background-color="{}"><mj-column><mj-text css-class="email-heading" font-family="Arial, sans-serif" font-size="24px" color="{}">{}</mj-text>"#,
            theme.background,
            theme.surface,
            theme.text,
            escape_xml(&self.heading)
        );
        for paragraph in &self.paragraphs {
            let _ = write!(
                mjml,
                r#"<mj-text font-family="Arial, sans-serif" font-size="16px" line-height="1.5" color="{}">{}</mj-text>"#,
                theme.text,
                escape_xml(paragraph)
            );
        }
        if let Some((label, url)) = cta {
            let _ = write!(
                mjml,
                r#"<mj-button font-family="Arial, sans-serif" align="left" href="{}" background-color="{}" color="{}">{}</mj-button>"#,
                escape_xml(url),
                theme.accent,
                theme.accent_text,
                escape_xml(label)
            );
        }
        if let Some(footer) = &self.footer {
            let _ = write!(
                mjml,
                r#"<mj-divider border-color="{}" border-width="1px" /><mj-text font-family="Arial, sans-serif" color="{}">{}</mj-text>"#,
                theme.border,
                theme.muted,
                escape_xml(footer)
            );
        }
        mjml.push_str("</mj-column></mj-section></mj-body></mjml>");
        Ok(mjml)
    }

    /// Render HTML and a plain-text alternative with the default compiler.
    ///
    /// ```
    /// let email = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received").render()?;
    /// assert_eq!(email.text, "Payment received");
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if CTA validation or compilation fails.
    pub fn render(&self) -> Result<RenderedEmail, MjmlError> {
        self.render_with(&MjmlCompiler::new())
    }

    /// Render HTML and a plain-text alternative with a configured compiler.
    ///
    /// ```
    /// use laravel_rust_mjml::{EmailTemplate, MjmlCompiler};
    ///
    /// let compiler = MjmlCompiler::builder().with_inline_css(false).build()?;
    /// let email = EmailTemplate::new("Receipt", "Payment received").render_with(&compiler)?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if CTA validation or compilation fails.
    pub fn render_with(&self, compiler: &MjmlCompiler) -> Result<RenderedEmail, MjmlError> {
        let html = compiler.compile(&self.to_mjml()?)?;
        Ok(RenderedEmail {
            subject: self.subject.clone(),
            html,
            text: self.plain_text(),
        })
    }

    fn plain_text(&self) -> String {
        let mut text: String = self.heading.chars().filter(|&c| is_xml_char(c)).collect();
        for paragraph in &self.paragraphs {
            text.push_str("\n\n");
            text.extend(paragraph.chars().filter(|&c| is_xml_char(c)));
        }
        if let Some((label, url)) = &self.cta {
            text.push_str("\n\n");
            text.extend(label.chars().filter(|&c| is_xml_char(c)));
            let _ = write!(text, ": {url}");
        }
        if let Some(footer) = &self.footer {
            text.push_str("\n\n");
            text.extend(footer.chars().filter(|&c| is_xml_char(c)));
        }
        text
    }
}

/// Subject and both body formats of a rendered transactional email.
///
/// ```
/// let email = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received").render()?;
/// assert_eq!(email.subject, "Receipt");
/// # Ok::<(), laravel_rust_mjml::MjmlError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedEmail {
    /// Subject line.
    pub subject: String,
    /// Rendered HTML body.
    pub html: String,
    /// Plain-text body with the heading, paragraphs, CTA, and footer when present.
    pub text: String,
}

fn validate_cta_url(value: &str) -> Result<(), MjmlError> {
    const INVALID: MjmlError = MjmlError::InvalidUrl("CTA URL");
    let (scheme, rest) = value.split_once("://").ok_or(INVALID)?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if !(scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
        || authority.is_empty()
        || value.contains('\\')
        || value.chars().any(char::is_control)
        || value.trim() != value
    {
        return Err(INVALID);
    }
    Url::parse(value).map_err(|_| INVALID)?;
    Ok(())
}

fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

fn escape_xml(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars().filter(|&c| is_xml_char(c)) {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(c),
        }
    }
    escaped
}
