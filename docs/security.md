# Security

`laravel-rust-mjml` parses MJML markup, inlines CSS, and renders HTML emails. Follow these practices in production:

## Template source vs untrusted user input

- Treat **raw MJML** (`compile`, `MjmlCompiler::compile`, `with_partial`) and **extra CSS** (`with_css`) as trusted application template source. Never concatenate untrusted user input directly into raw MJML strings.
- Use `EmailTemplate` and `EmailTheme` when inserting user-provided text, links, or palette colors into transactional emails. `EmailTemplate` strips illegal XML characters, XML-escapes all text and attributes, validates `#RGB`/`#RRGGBB` hex colors, and requires absolute `http://` or `https://` CTA URLs (rejecting `javascript:`, `data:`, and control characters).

## Safe include, stylesheet, and resource boundaries

- `mrml` is compiled without filesystem (`local-loader`) or network (`http-loader`) include loaders. `<mj-include>` is rejected by default and resolves only explicit in-memory partials registered via `with_partial`.
- CSS inlining runs via `laravel-rust-mail-css-inliner` with `LinkPolicy::Ignore` by default, preventing outbound stylesheet fetches.
- Default resource caps (`DEFAULT_MAX_INPUT_BYTES = 512 KiB`, `DEFAULT_MAX_OUTPUT_BYTES = 2 MiB`) apply to root input, each partial, cumulative partial expansion (`BoundedIncludes`, defending against include cycles), rendered HTML, and CSS-inlined output.
- A pre-parse guard rejects malformed conditional comments before handing documents or partials to `mrml` / `htmlparser`.

See the [threat model](https://github.com/bowerbird-si/laravel-rust-mjml/blob/main/design/threat-model.md) for the complete asset, threat, and fuzzing overview.
