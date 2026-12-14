# ADR 0001: Real MJML Compilation with `mrml` and `laravel-rust-mail-css-inliner`

## Status

Accepted

## Context

Hand-crafted HTML email strings duplicate layout work and drift from MJML semantics, while enabling arbitrary MJML `<mj-include>` loaders (filesystem or HTTP) or remote `<link rel="stylesheet">` fetches opens SSRF and local file disclosure paths.

## Decision

1. **Compile MJML with `mrml 7` (`parse` + `render` only).** Omit `local-loader` and `http-loader` at compile time. Reject `<mj-include>` by default and support only explicitly registered in-memory partials (`with_partial`) guarded by `BoundedIncludes` so recursive or repeated includes cannot exceed the input byte budget.
2. **Inline CSS with `laravel-rust-mail-css-inliner` / `laravel-rust-mail-css-inliner-core`.** Run CSS inlining by default with `LinkPolicy::Ignore` and the compiler's `max_output_bytes` limit so `<mj-style>` and caller-supplied extra CSS are inlined safely without external stylesheet fetches.
3. **Provide a brand-free `EmailTemplate` builder and `MjmlMailable`.** Generate XML-escaped MJML with validated hex colors and absolute `http://`/`https://` CTA URLs, compile it through the same `MjmlCompiler` pipeline, and expose `MjmlMailable` for Laravel for Rust 0.3.

## Consequences

- Template authors get real responsive MJML output and CSS inlining with bounded memory and zero implicit network or filesystem access.
- Untrusted user text and URLs passed through `EmailTemplate` are escaped and validated before entering `mrml`, while raw MJML and extra CSS remain clearly documented as template source.
