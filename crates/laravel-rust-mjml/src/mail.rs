use laravel::mail::{Mailable, Message};

use crate::{EmailTemplate, MjmlCompiler, MjmlError, RenderedEmail};

/// Laravel mailable backed by raw MJML or a transactional template.
///
/// ```
/// use laravel::mail::Mailable;
/// use laravel_rust_mjml::{EmailTemplate, MjmlMailable};
///
/// let message = MjmlMailable::from_template(EmailTemplate::new("Receipt", "Paid")).build()?;
/// # Ok::<(), laravel::Error>(())
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct MjmlMailable {
    source: Source,
    text: Option<String>,
    compiler: MjmlCompiler,
}

#[derive(Clone, Debug)]
enum Source {
    Mjml { subject: String, mjml: String },
    Template(Box<EmailTemplate>),
}

impl MjmlMailable {
    /// Build a mailable from a subject and raw MJML.
    ///
    /// ```
    /// let mailable = laravel_rust_mjml::MjmlMailable::from_mjml("Receipt", "<mjml><mj-body /></mjml>");
    /// ```
    pub fn from_mjml(subject: impl Into<String>, mjml: impl Into<String>) -> Self {
        Self {
            source: Source::Mjml {
                subject: subject.into(),
                mjml: mjml.into(),
            },
            text: None,
            compiler: MjmlCompiler::new(),
        }
    }

    /// Build a mailable with the template's HTML and plain text.
    ///
    /// ```
    /// use laravel_rust_mjml::{EmailTemplate, MjmlMailable};
    ///
    /// let mailable = MjmlMailable::from_template(EmailTemplate::new("Receipt", "Paid"));
    /// ```
    pub fn from_template(template: EmailTemplate) -> Self {
        Self {
            source: Source::Template(Box::new(template)),
            text: None,
            compiler: MjmlCompiler::new(),
        }
    }

    /// Supply a plain-text alternative, overriding any generated text.
    ///
    /// ```
    /// let mailable = laravel_rust_mjml::MjmlMailable::from_mjml("Receipt", "<mjml><mj-body /></mjml>")
    ///     .with_text("Payment received.");
    /// ```
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Use a configured compiler when rendering the body.
    ///
    /// ```
    /// use laravel_rust_mjml::{MjmlCompiler, MjmlMailable};
    ///
    /// let compiler = MjmlCompiler::builder().with_inline_css(false).build()?;
    /// let mailable = MjmlMailable::from_mjml("Receipt", "<mjml><mj-body /></mjml>")
    ///     .with_compiler(compiler);
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    pub fn with_compiler(mut self, compiler: MjmlCompiler) -> Self {
        self.compiler = compiler;
        self
    }
}

impl Mailable for MjmlMailable {
    fn build(&self) -> laravel::Result<Message> {
        Ok(match &self.source {
            Source::Mjml { subject, mjml } => {
                self.compiler.build_message(subject, mjml, self.text.as_deref())?
            }
            Source::Template(template) => {
                let mut rendered = template.render_with(&self.compiler)?;
                if let Some(text) = &self.text {
                    rendered.text.clone_from(text);
                }
                rendered.into_message()
            }
        })
    }
}

impl RenderedEmail {
    /// Copy the subject, HTML, and text into a Laravel message.
    ///
    /// ```
    /// let email = laravel_rust_mjml::EmailTemplate::new("Receipt", "Payment received").render()?;
    /// let message = email.into_message();
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    pub fn into_message(&self) -> Message {
        Message::new()
            .subject(&self.subject)
            .html(self.html.clone())
            .text(self.text.clone())
    }
}

impl MjmlCompiler {
    /// Compile raw MJML and build a Laravel message with optional plain text.
    ///
    /// ```
    /// let message = laravel_rust_mjml::MjmlCompiler::new().build_message(
    ///     "Receipt", "<mjml><mj-body /></mjml>", Some("Payment received."),
    /// )?;
    /// # Ok::<(), laravel_rust_mjml::MjmlError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if compilation or a size check fails.
    pub fn build_message(&self, subject: &str, mjml: &str, text: Option<&str>) -> Result<Message, MjmlError> {
        let message = Message::new().subject(subject).html(self.compile(mjml)?);
        Ok(match text {
            Some(text) => message.text(text.to_owned()),
            None => message,
        })
    }
}
