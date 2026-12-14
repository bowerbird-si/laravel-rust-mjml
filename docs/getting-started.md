# Getting started

Install `laravel-rust-mjml` alongside Laravel for Rust 0.3:

```shellscript
cargo add laravel-rust-mjml --git https://github.com/bowerbird-si/laravel-rust-mjml
```

## Compile MJML and render a Laravel mailable

Wrap either a raw MJML document (`MjmlMailable::from_mjml`) or a brand-free transactional template (`MjmlMailable::from_template`) in `MjmlMailable`, which implements `laravel::mail::Mailable`:

```rust
use laravel::mail::Mailable;
use laravel_rust_mjml::{EmailTemplate, EmailTheme, MjmlMailable};

fn build_receipt_mail() -> laravel::Result<laravel::mail::Message> {
    let theme = EmailTheme::default().accent("#036")?;
    let template = EmailTemplate::new("Receipt", "Payment received")
        .with_preheader("Your receipt is ready.")
        .with_paragraph("Thank you for your order.")
        .with_cta("View receipt", "https://example.com/receipts/42")
        .with_footer("Example Billing")
        .with_theme(theme);

    MjmlMailable::from_template(template).build()
}
```

`MjmlMailable` compiles MJML with `mrml` and inlines CSS with `laravel-rust-mail-css-inliner` automatically. You can pass it directly to `laravel::mail::render(...)`, `laravel::mail::to(...).send(...)`, or assert on it with `laravel::mail::fake()`.

See the [compiled quick-start example](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/crates/laravel-rust-mjml/examples/quickstart.rs), the [Laravel mail preview example](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/crates/laravel-rust-mjml/examples/laravel.rs), and the [security guide](security.md).
