//! Preview a Laravel mailable backed by an MJML template.

use laravel::{Application, mail};
use laravel_rust_mjml::{EmailTemplate, MjmlMailable};

#[tokio::main(flavor = "current_thread")]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_envs([
            ("APP_ENV", "testing"),
            ("MAIL_FROM_ADDRESS", "sender@example.test"),
        ])
        .try_create()?;
    app.scope(async || {
        let template = EmailTemplate::new("Receipt", "Payment received")
            .with_cta("View receipt", "https://example.com/receipts/42");
        let preview = mail::render(MjmlMailable::from_template(template))?;
        println!("{}", preview.subject());
        Ok(())
    })
    .await
}
