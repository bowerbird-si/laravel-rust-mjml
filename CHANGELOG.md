# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5) and `laravel-rust-mail-css-inliner` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5) and `laravel-rust-mail-css-inliner` 0.5 (was 0.4).

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-mjml = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-mjml = "0.4"
```

If your application depends on `laravel-rust-mail-css-inliner` as well, update it to `"0.5"`.

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4) and `laravel-rust-mail-css-inliner` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4) and `laravel-rust-mail-css-inliner` 0.4 (was 0.3).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-mjml = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-mjml = "0.3"
```

If your application depends on `laravel-rust-mail-css-inliner` as well, update it to `"0.4"`.

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-mjml = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-mjml = "0.2"
```


## [0.1.0] - 2026-12-14

### Added

- `MjmlCompiler`, `MjmlCompilerBuilder`, and `compile` compiling MJML with `mrml 7` (`parse` and `render` only — no filesystem or HTTP include loaders) and inlining CSS via `laravel-rust-mail-css-inliner` / `laravel-rust-mail-css-inliner-core` (`LinkPolicy::Ignore` by default).
- Bounded in-memory partial support (`with_partial` + `BoundedIncludes` expansion budget), input/output byte limits (`DEFAULT_MAX_INPUT_BYTES = 512 KiB`, `DEFAULT_MAX_OUTPUT_BYTES = 2 MiB`), HTTPS-only `with_social_icon_origin`, and a pre-parse guard for malformed conditional comments.
- Brand-free `EmailTemplate`, `EmailTheme`, and `RenderedEmail` builder generating XML-escaped MJML with validated `#RGB`/`#RRGGBB` colors, strict `http://`/`https://` CTA URLs, real `mrml` + CSS-inliner rendering, and plain-text output.
- Default `laravel` feature adding `MjmlMailable` (`laravel::mail::Mailable`), `RenderedEmail::into_message`, and `MjmlCompiler::build_message`.
- Threat model (`design/threat-model.md`) and three libFuzzer targets (`compile_mjml`, `compile_with_partials`, `email_template`) with 18 committed synthetic seed corpus files.
