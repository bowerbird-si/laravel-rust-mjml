# laravel-rust-mjml

MJML email compiler with `mrml` and CSS inlining via `laravel-rust-mail-css-inliner` for Laravel for Rust.

Community package, not affiliated with Laravel.

- [Getting started](getting-started.md) — install the crate and render MJML emails or transactional templates with `MjmlMailable` in Laravel for Rust 0.5.
- [Cookbook](cookbook.md) — in-memory `<mj-include>` partials, extra CSS inlining, custom size limits, and standalone `--no-default-features` use.
- [Security](security.md) — template source trust boundaries, blocked filesystem/network includes, `LinkPolicy::Ignore`, resource budgets, and `EmailTemplate` escaping.
- [Troubleshooting](troubleshooting.md) — resolving blocked `<mj-include>` tags, conditional comment syntax errors, URL validation failures, and size limits.
