# Troubleshooting

## `MjmlError::Parse` on `<mj-include>`

`<mj-include>` is rejected by default (`NoopIncludeLoader`) to prevent filesystem and network access. Register every allowed partial explicitly in memory using `MjmlCompilerBuilder::with_partial(name, source)`.

## `MjmlError::InvalidPartialName`

Partial names must be non-empty, contain no control characters, and contain no `..` path traversal segments.

## `MjmlError::Parse("malformed conditional comment")`

`laravel-rust-mjml` checks recognized conditional comment prefixes (`<!--[if`, `<![if`, `<![endif`, `<!--<![endif`) before invoking `mrml` to prevent upstream tokenizer panics on unclosed or malformed delimiters. Close conditional comments with `]>` or `]-->`.

## `MjmlError::InvalidUrl` on a CTA link or social icon origin

- `EmailTemplate::with_cta` validates that URLs use `http://` or `https://` with a non-empty host and no control characters, backslashes, or leading/trailing whitespace (`javascript:`, `data:`, `file:`, and relative paths are rejected).
- `MjmlCompilerBuilder::with_social_icon_origin` requires a strict `https://` origin without userinfo, path segments, query strings, or fragments.

## `MjmlError::InputTooLarge` or `MjmlError::OutputTooLarge`

Default caps are 512 KiB for input (and cumulative partial expansion) and 2 MiB for rendered HTML (before and after CSS inlining). Adjust them explicitly with `with_max_input_bytes` and `with_max_output_bytes`.
