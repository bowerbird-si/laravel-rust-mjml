# Specification: `laravel-rust-mjml`

## Purpose

`laravel-rust-mjml` compiles MJML documents to responsive HTML email using `mrml` and inlines CSS via `laravel-rust-mail-css-inliner`, provides a brand-free transactional `EmailTemplate` + `EmailTheme` builder with XML escaping and URL/color validation, and integrates with Laravel for Rust 0.3 mail via `MjmlMailable`.

## Design goals

- **Real MJML compilation with `mrml` + safe include boundaries.** Uses `mrml 7` with only `parse` and `render` features enabled (no `http-loader` or `local-loader`). `<mj-include>` is rejected by default (`NoopIncludeLoader`) and can only resolve caller-registered in-memory partials (`with_partial`) under an expansion budget matching `max_input_bytes` (`BoundedIncludes`), preventing SSRF, filesystem disclosure, and include-cycle amplification.
- **CSS inlining via `laravel-rust-mail-css-inliner`.** Enabled by default (`LinkPolicy::Ignore`), inlining `<mj-style>` and optional extra stylesheets (`with_css`) while respecting `max_output_bytes` before and after inlining. Callers can customize `InlinerOptions` or disable inlining via `with_inline_css(false)`.
- **Pre-parse defensive guards & bounded resources.** Enforces `DEFAULT_MAX_INPUT_BYTES` (512 KiB) and `DEFAULT_MAX_OUTPUT_BYTES` (2 MiB) by default, guards against `htmlparser 0.2.1` conditional-comment tokenizer panics across both root documents and partials, and enforces HTTPS-only `with_social_icon_origin`.
- **Brand-free transactional template builder.** `EmailTemplate` + `EmailTheme` carry neutral default colors, no default footer or application branding, validated `#RGB`/`#RRGGBB` hex colors, strict `http://`/`https://` CTA URL validation, XML character filtering and escaping, real `mrml` + CSS-inliner rendering, and plain-text generation.
- **Laravel 0.3 mail integration + standalone core.** Default `laravel` feature provides `MjmlMailable` (`laravel::mail::Mailable`), `RenderedEmail::into_message`, and `MjmlCompiler::build_message`. Disabling default features (`--no-default-features`) keeps the full MJML compiler, CSS inliner (`laravel-rust-mail-css-inliner-core`), and `EmailTemplate` builder without depending on `laravel-rust`.
