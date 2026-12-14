#![no_main]

use laravel_rust_mjml::{DEFAULT_MAX_OUTPUT_BYTES, EmailTemplate, EmailTheme};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let mut fields = input.splitn(8, "\n---\n");
    let subject = fields.next().unwrap_or_default();
    let heading = fields.next().unwrap_or_default();
    let paragraph = fields.next().unwrap_or_default();
    let label = fields.next().unwrap_or_default();
    let url = fields.next().unwrap_or_default();
    let color = fields.next().unwrap_or_default();
    let preheader = fields.next().unwrap_or_default();
    let footer = fields.next();
    let mut template = EmailTemplate::new(subject, heading)
        .with_preheader(preheader)
        .with_paragraph(paragraph);
    if !url.is_empty() || !label.is_empty() {
        template = template.with_cta(label, url);
    }
    if let Ok(theme) = EmailTheme::default().accent(color) {
        template = template.with_theme(theme);
    }
    if let Some(footer) = footer {
        template = template.with_footer(footer);
    }
    if let Ok(email) = template.render() {
        assert_eq!(email.subject, subject);
        assert!(email.html.len() <= DEFAULT_MAX_OUTPUT_BYTES);
    }
});
