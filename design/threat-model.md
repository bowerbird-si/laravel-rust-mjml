# Threat Model: `laravel-rust-mjml`

## Assets and trust boundaries

1. **Template source (`compile`, `MjmlCompiler::compile`, `with_partial`, `with_css`)** — MJML markup and CSS intended to be trusted application templates, though applications may accidentally pass untrusted or malformed markup.
2. **User-supplied content inside `EmailTemplate`** — subject, preheader, heading, paragraphs, CTA label, CTA URL, footer, and custom theme colors crossing from untrusted application input into rendered HTML and plain-text email.
3. **Server CPU, memory, filesystem, and internal network** — protected against SSRF, local file disclosure, include-cycle amplification, oversized allocations, and parser panics.

## Threats and mitigations

| Threat | Mitigation in crate | Application responsibility |
|---|---|---|
| **SSRF or local file disclosure via `<mj-include>`** | `mrml` is compiled without `http-loader` or `local-loader`. Default `ParserOptions` uses `NoopIncludeLoader`, rejecting all `<mj-include>` tags. Registered partials (`with_partial`) resolve strictly from an in-memory map (`MemoryIncludeLoader`) after validating partial names (non-empty, no `..` path segments, no control chars). | Never register untrusted filesystem contents as partials; keep raw MJML as application template source. |
| **SSRF via `<link rel="stylesheet">` during CSS inlining** | `MjmlCompiler` explicitly configures `LinkPolicy::Ignore` (whereas `InlinerOptions::default()` uses `LinkPolicy::Reject`) and exposes no custom stylesheet loader hook, so server-side fetching is disabled and stylesheet `<link>` tags are preserved unchanged. | Keep `LinkPolicy::Ignore` (or use `LinkPolicy::Reject` via `with_inliner_options` if stylesheet `<link>` tags should fail compilation) and supply extra CSS in memory with `with_css`. |
| **Include cycles or amplification / memory exhaustion** | `max_input_bytes` (default 512 KiB) bounds the root MJML document, each registered partial, and the cumulative expansion budget in `BoundedIncludes` (charging at least 1 byte per resolution, terminating cycles and empty-partial loops). `max_output_bytes` (default 2 MiB) is enforced both after `mrml` rendering and during/after CSS inlining. | Keep limits tight for your templates; do not compile unbounded user-uploaded MJML. |
| **HTML/XSS/attribute injection in transactional emails** | `EmailTemplate::to_mjml` filters illegal XML characters and XML-escapes all text and attribute values (`&`, `<`, `>`, `"`, `'`). `EmailTheme` setters accept only `#RGB` or `#RRGGBB` hex colors. `validate_cta_url` requires absolute `http://` or `https://` URLs with non-empty authority and rejects `javascript:`, `data:`, `file:`, relative paths, backslashes, whitespace padding, and control characters. | Use `EmailTemplate` (not raw string interpolation into MJML) whenever interpolating untrusted user text or links. |
| **Insecure or malformed social icon origin** | `with_social_icon_origin` requires strict `https://` with no userinfo, path, query, fragment, whitespace, or control characters. | Supply only a trusted HTTPS asset origin if overriding MJML's default social icons. |
| **Upstream tokenizer panics on malformed conditional comments** | Pre-parse guard (`has_closed_conditional_comments`) validates recognized conditional comment prefixes (`<!--[if`, `<![if`, `<![endif`, `<!--<![endif`) in both root MJML documents and resolved partials before invoking `mrml` / `htmlparser 0.2.1`. | Handle `MjmlError` without panicking. |
| **Unsafe code or library panics** | `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, denied library `unwrap`/`expect`, and three libFuzzer targets seeded with 18 committed synthetic inputs. | Treat `MjmlError` as non-exhaustive when matching errors. |

## Fuzzing

The `fuzz/` workspace (excluded from the root workspace) provides three libFuzzer targets with 18 committed synthetic seed corpus files under `fuzz/corpus/`:
- `compile_mjml` — feeds arbitrary UTF-8 strings into `compile()`, asserting output stays within `DEFAULT_MAX_OUTPUT_BYTES` and never panics.
- `compile_with_partials` — splits fuzz input into `(name, partial, root)`, registers the partial via `MjmlCompiler::builder().with_partial(...)`, compiles `root`, and asserts output stays within `DEFAULT_MAX_OUTPUT_BYTES`.
- `email_template` — splits fuzz input into subject, heading, paragraph, CTA label/URL, accent color, preheader, and footer, exercises `EmailTheme::accent` and `EmailTemplate::render`, and asserts subject preservation and `DEFAULT_MAX_OUTPUT_BYTES`.
