#![no_main]

use laravel_rust_mjml::{DEFAULT_MAX_OUTPUT_BYTES, MjmlCompiler};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let mut fields = input.splitn(3, "\n---\n");
    let name = fields.next().unwrap_or_default();
    let partial = fields.next().unwrap_or_default();
    let root = fields
        .next()
        .unwrap_or("<mjml><mj-body><mj-include path=\"part.mjml\" /></mj-body></mjml>");
    if let Ok(builder) = MjmlCompiler::builder().with_partial(name, partial)
        && let Ok(compiler) = builder.build()
        && let Ok(html) = compiler.compile(root)
    {
        assert!(html.len() <= DEFAULT_MAX_OUTPUT_BYTES);
    }
});
