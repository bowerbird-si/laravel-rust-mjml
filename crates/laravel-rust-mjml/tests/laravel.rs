//! Integration tests for Laravel mailable rendering and the mail fake.

#![cfg(feature = "laravel")]

use laravel::{Application, mail};
use laravel_rust_mjml::{EmailTemplate, MjmlCompiler, MjmlMailable};

const RAW: &str = r#"<mjml><mj-head><mj-style>.notice div { color: #123456 !important; }</mj-style></mj-head><mj-body><mj-section><mj-column><mj-text css-class="notice">Paid</mj-text></mj-column></mj-section></mj-body></mjml>"#;

fn app() -> laravel::Result<Application> {
    Ok(Application::configure()
        .with_envs([
            ("APP_ENV", "testing"),
            ("MAIL_MAILER", "log"),
            ("MAIL_FROM_ADDRESS", "sender@example.test"),
        ])
        .try_create()?)
}

#[tokio::test]
async fn renders_raw_mjml_in_laravel() -> laravel::Result<()> {
    app()?
        .scope(async || {
            let email = mail::render(MjmlMailable::from_mjml("Receipt", RAW).with_text("Paid in full"))?;
            assert_eq!(email.subject(), "Receipt");
            assert!(
                email
                    .html()
                    .is_some_and(|html| html.contains("color: #123456 !important\">Paid"))
            );
            assert_eq!(email.text(), Some("Paid in full"));
            Ok(())
        })
        .await
}

#[tokio::test]
async fn fake_records_a_rendered_template_with_plain_text() -> laravel::Result<()> {
    app()?
        .scope(async || {
            let fake = mail::fake();
            let template = EmailTemplate::new("Receipt", "Paid").with_paragraph("Your receipt is ready.");
            mail::to("recipient@example.test")
                .send(MjmlMailable::from_template(template))
                .await?;
            fake.assert_sent_times::<MjmlMailable>(1)
                .assert_sent_where::<MjmlMailable>(|sent| {
                    sent.has_to("recipient@example.test")
                        && sent.subject() == "Receipt"
                        && sent
                            .html()
                            .is_some_and(|html| html.contains("Your receipt is ready."))
                        && sent.text() == Some("Paid\n\nYour receipt is ready.")
                });
            Ok(())
        })
        .await
}

#[tokio::test]
async fn renders_messages_and_respects_the_compiler_and_text_override() -> laravel::Result<()> {
    app()?
        .scope(async || {
            let compiler = MjmlCompiler::builder().with_inline_css(false).build()?;
            let email = mail::render(compiler.build_message("Receipt", RAW, None)?)?;
            assert_eq!(email.subject(), "Receipt");
            assert!(
                email
                    .html()
                    .is_some_and(|html| html.contains(".notice div { color: #123456 !important; }"))
            );
            assert!(email.text().is_none());

            let rendered = EmailTemplate::new("Receipt", "Paid").render()?;
            assert_eq!(mail::render(rendered.into_message())?.text(), Some("Paid"));
            let custom = MjmlMailable::from_template(EmailTemplate::new("Receipt", "Paid"))
                .with_compiler(
                    MjmlCompiler::builder()
                        .with_css(".email-heading div { color: #234567 !important; }")
                        .build()?,
                )
                .with_text("Overridden text");
            let email = mail::render(custom)?;
            assert_eq!(email.text(), Some("Overridden text"));
            assert!(email.html().is_some_and(|html| html.contains("color: #234567")));
            Ok(())
        })
        .await
}
