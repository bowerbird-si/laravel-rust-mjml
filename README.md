# laravel-rust-mjml

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-mjml/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-mjml/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-mjml?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-mjml) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-mjml?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-mjml) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

MJML email compiler with `mrml` and CSS inlining via `laravel-rust-mail-css-inliner` for Laravel for Rust. Compile MJML documents with safe in-memory partials and strict input/output byte caps, build brand-free transactional emails with XML escaping and validated links via `EmailTemplate`, and send them through Laravel 0.5 with `MjmlMailable`.

## Quick start

```shellscript
cargo add laravel-rust-mjml
```

```rust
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
```

See the [compiled quick-start example](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/crates/laravel-rust-mjml/examples/quickstart.rs) and the [Laravel mail preview example](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/crates/laravel-rust-mjml/examples/laravel.rs).

## Installation and configuration

See the [getting started guide](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/docs/getting-started.md) for Laravel 0.5 `MjmlMailable` usage, [cookbook](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/docs/cookbook.md) for in-memory partials and `--no-default-features`, and [security guide](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/docs/security.md) for template trust boundaries and resource caps.

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-mjml` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
21 tests · 3 fuzz targets (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-rust-mail-css-inliner`](https://github.com/bowerbird-si/laravel-rust-mail-css-inliner): HTML email CSS inlining used by MjmlCompiler.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Built for Laravel for Rust on [mrml](https://github.com/jdrouet/mrml) and [laravel-rust-mail-css-inliner](https://github.com/bowerbird-si/laravel-rust-mail-css-inliner).

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
