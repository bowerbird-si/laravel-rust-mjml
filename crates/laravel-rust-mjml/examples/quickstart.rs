//! Compile raw MJML and render a transactional email.

use laravel_rust_mjml::{EmailTemplate, MjmlError, compile};

fn main() -> Result<(), MjmlError> {
    let html = compile(
        r#"<mjml>
  <mj-head><mj-style>.notice div { color: #036 !important; }</mj-style></mj-head>
  <mj-body><mj-section><mj-column>
    <mj-text css-class="notice">Payment received.</mj-text>
  </mj-column></mj-section></mj-body>
</mjml>"#,
    )?;
    println!("Raw MJML rendered to {} bytes of HTML.", html.len());

    let email = EmailTemplate::new("Receipt", "Payment received")
        .with_paragraph("Your receipt is ready.")
        .with_cta("View receipt", "https://example.com/receipts/42")
        .render()?;
    println!("{}\n\n{}", email.subject, email.text);
    Ok(())
}
