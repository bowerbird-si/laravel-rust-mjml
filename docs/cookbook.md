# Cookbook

## Register in-memory `<mj-include>` partials and extra CSS

`<mj-include>` is blocked by default so templates cannot read the filesystem or network. Register explicit in-memory partials with `with_partial` and optional extra CSS with `with_css`:

```rust
use laravel_rust_mjml::{MjmlCompiler, MjmlError};

fn compile_with_header() -> Result<String, MjmlError> {
    let compiler = MjmlCompiler::builder()
        .with_partial(
            "header.mjml",
            r#"<mj-section><mj-column><mj-text css-class="banner">Notice</mj-text></mj-column></mj-section>"#,
        )?
        .with_css(".banner div { color: #036 !important; }")
        .build()?;

    compiler.compile(r#"<mjml><mj-body><mj-include path="header.mjml" /></mj-body></mjml>"#)
}
```

## Disable CSS inlining or customize limits

```rust
use laravel_rust_mjml::{MjmlCompiler, MjmlError};

fn custom_compiler() -> Result<MjmlCompiler, MjmlError> {
    MjmlCompiler::builder()
        .with_inline_css(false)
        .with_disable_comments(true)
        .with_max_input_bytes(128 * 1024)?
        .with_max_output_bytes(512 * 1024)?
        .build()
}
```

## Use without Laravel (`--no-default-features`)

Disable default features to compile MJML, inline CSS (`laravel-rust-mail-css-inliner-core`), and render `EmailTemplate` without depending on `laravel-rust`:

```shellscript
cargo add laravel-rust-mjml --no-default-features --git https://github.com/bowerbird-si/laravel-rust-mjml
```

```rust
use laravel_rust_mjml::{EmailTemplate, MjmlError, compile};

fn standalone() -> Result<(), MjmlError> {
    let html = compile(
        r#"<mjml><mj-body><mj-section><mj-column><mj-text>Hello</mj-text></mj-column></mj-section></mj-body></mjml>"#,
    )?;
    assert!(html.contains("Hello"));

    let email = EmailTemplate::new("Update", "Status update")
        .with_paragraph("All systems are operational.")
        .render()?;
    assert!(email.text.contains("All systems are operational."));
    Ok(())
}
```
