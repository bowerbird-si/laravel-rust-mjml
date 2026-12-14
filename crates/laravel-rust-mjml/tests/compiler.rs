//! Integration tests for the raw MJML compiler.

use laravel_rust_mjml::{
    DEFAULT_MAX_INPUT_BYTES, DEFAULT_MAX_OUTPUT_BYTES, InlinerOptions, MjmlCompiler, MjmlError, compile,
};

const EMPTY: &str = "<mjml><mj-body /></mjml>";
const STYLED: &str = r#"<mjml>
  <mj-head><mj-style>.notice div { color: #123456 !important; }</mj-style></mj-head>
  <mj-body><mj-section><mj-column>
    <mj-text css-class="notice">Payment received</mj-text>
    <mj-button href="https://example.com/receipts/42">View receipt</mj-button>
  </mj-column></mj-section></mj-body>
</mjml>"#;

fn with_include(path: &str) -> String {
    format!(r#"<mjml><mj-body><mj-include path="{path}" /></mj-body></mjml>"#)
}

#[test]
fn renders_mjml_and_inlines_head_css() -> Result<(), MjmlError> {
    let html = compile(STYLED)?;
    assert!(
        html.contains("color: #123456 !important\">Payment received"),
        "{html}"
    );
    assert!(html.contains("href=\"https://example.com/receipts/42\""));
    assert!(html.contains("View receipt"));
    Ok(())
}

#[test]
fn appends_css_and_can_skip_inlining() -> Result<(), MjmlError> {
    let compiler = MjmlCompiler::builder()
        .with_css(".notice div { letter-spacing: 3px; }")
        .with_css(".notice div { font-weight: bold; }")
        .build()?;
    let html = compiler.compile(STYLED)?;
    let start_tag = html
        .split(">Payment received")
        .next()
        .and_then(|before_text| before_text.rsplit('<').next())
        .unwrap_or_default();
    assert!(start_tag.contains("letter-spacing: 3px"), "{start_tag}");
    assert!(start_tag.contains("font-weight: bold"), "{start_tag}");

    let compiler = MjmlCompiler::builder()
        .with_inline_css(false)
        .with_css(".notice div { letter-spacing: 3px; }")
        .build()?;
    let html = compiler.compile(STYLED)?;
    assert!(html.contains(".notice div { color: #123456 !important; }"));
    assert!(!html.contains("color: #123456 !important\">Payment received"));
    assert!(!html.contains("letter-spacing: 3px"));
    Ok(())
}

#[test]
fn stylesheet_links_are_ignored_by_default_and_explicit_policy_is_preserved() -> Result<(), MjmlError> {
    let raw = r#"<mjml><mj-head><mj-raw><link rel="stylesheet" href="https://example.test/mail.css" /></mj-raw></mj-head><mj-body /></mjml>"#;
    assert!(compile(raw)?.contains("https://example.test/mail.css"));
    assert!(matches!(
        MjmlCompiler::builder()
            .with_inliner_options(InlinerOptions::default())
            .build()?
            .compile(raw),
        Err(MjmlError::CssInline(_))
    ));
    Ok(())
}

#[test]
fn rejects_includes_by_default_and_resolves_only_registered_names() -> Result<(), MjmlError> {
    let compiler = MjmlCompiler::builder()
        .with_partial(
            "parts/details.mjml",
            "<mj-section><mj-column><mj-text>Registered details</mj-text></mj-column></mj-section>",
        )?
        .build()?;
    let included = with_include("parts/details.mjml");
    assert!(matches!(compile(&included), Err(MjmlError::Parse(_))));
    assert!(compiler.compile(&included)?.contains("Registered details"));

    for path in [
        "missing.mjml",
        "parts/../parts/details.mjml",
        "file:///example.test/receipt.mjml",
        "https://example.test/receipt.mjml",
    ] {
        let input = with_include(path);
        assert!(matches!(compile(&input), Err(MjmlError::Parse(_))), "{path}");
        assert!(
            matches!(compiler.compile(&input), Err(MjmlError::Parse(_))),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn validates_partial_names_and_sizes_in_either_configuration_order() -> Result<(), MjmlError> {
    for name in [
        "",
        " ",
        "../details",
        "a/../details",
        "a\\..\\details",
        "line\nfeed",
    ] {
        assert!(matches!(
            MjmlCompiler::builder().with_partial(name, ""),
            Err(MjmlError::InvalidPartialName)
        ));
    }
    let builder = MjmlCompiler::builder().with_max_input_bytes(1)?;
    assert!(matches!(
        builder.with_partial("details", "é"),
        Err(MjmlError::InputTooLarge {
            size: 2,
            max_bytes: 1
        })
    ));
    let builder = MjmlCompiler::builder().with_partial("details", "é")?;
    assert!(matches!(
        builder.with_max_input_bytes(1),
        Err(MjmlError::InputTooLarge {
            size: 2,
            max_bytes: 1
        })
    ));
    Ok(())
}

#[test]
fn bounds_cycles_and_repeated_expansions() -> Result<(), MjmlError> {
    let cyclic = MjmlCompiler::builder()
        .with_partial("cycle", r#"<mj-include path="cycle" />"#)?
        .build()?;
    assert!(matches!(
        cyclic.compile(&with_include("cycle")),
        Err(MjmlError::Parse(_))
    ));
    let compiler = MjmlCompiler::builder()
        .with_max_input_bytes(128)?
        .with_partial("part", format!("<mj-raw>{}</mj-raw>", "x".repeat(80)))?
        .build()?;
    let repeated = r#"<mjml><mj-body><mj-include path="part" /><mj-include path="part" /></mj-body></mjml>"#;
    assert!(matches!(compiler.compile(repeated), Err(MjmlError::Parse(_))));
    assert!(compiler.compile(&with_include("part")).is_ok());
    Ok(())
}

#[test]
fn checks_document_and_rendered_html_byte_limits() -> Result<(), MjmlError> {
    assert_eq!(DEFAULT_MAX_INPUT_BYTES, 512 * 1024);
    assert_eq!(DEFAULT_MAX_OUTPUT_BYTES, 2 * 1024 * 1024);
    assert!(matches!(
        MjmlCompiler::builder().with_max_input_bytes(0),
        Err(MjmlError::InvalidLimit)
    ));
    assert!(matches!(
        MjmlCompiler::builder().with_max_output_bytes(0),
        Err(MjmlError::InvalidLimit)
    ));
    let compiler = MjmlCompiler::builder().with_max_input_bytes(1)?.build()?;
    assert!(matches!(
        compiler.compile("é"),
        Err(MjmlError::InputTooLarge {
            size: 2,
            max_bytes: 1
        })
    ));
    let compiler = MjmlCompiler::builder()
        .with_inline_css(false)
        .with_max_input_bytes(EMPTY.len())?
        .build()?;
    let size = compiler.compile(EMPTY)?.len();
    let compiler = MjmlCompiler::builder().with_max_output_bytes(size - 1)?.build()?;
    assert!(matches!(
        compiler.compile(EMPTY),
        Err(MjmlError::OutputTooLarge { size: actual, max_bytes })
            if actual == size && max_bytes == size - 1
    ));
    Ok(())
}

#[test]
fn bounds_output_during_inlining() -> Result<(), MjmlError> {
    let rendered = MjmlCompiler::builder()
        .with_inline_css(false)
        .build()?
        .compile(STYLED)?;
    let compiler = MjmlCompiler::builder()
        .with_css(".notice div { font-family: Verdana, Geneva, sans-serif; letter-spacing: 200px; }")
        .with_max_output_bytes(rendered.len())?
        .build()?;
    assert!(matches!(
        compiler.compile(STYLED),
        Err(MjmlError::CssInline(laravel_rust_mail_css_inliner_core::Error::OutputTooLarge { limit }))
            if limit == rendered.len()
    ));
    Ok(())
}

#[test]
fn controls_template_comments() -> Result<(), MjmlError> {
    let raw = "<mjml><mj-body><!-- template note --></mj-body></mjml>";
    assert!(compile(raw)?.contains("<!-- template note -->"));
    let html = MjmlCompiler::builder()
        .with_disable_comments(true)
        .build()?
        .compile(raw)?;
    assert!(!html.contains("template note"));
    Ok(())
}

#[test]
fn validates_and_uses_a_strict_https_icon_origin() -> Result<(), MjmlError> {
    for origin in [
        "http://example.test",
        "https:///example.test",
        "https://example.test/icons",
        "https://example.test/./",
        "https://example.test?",
        "https://example.test#",
        "https://@example.test",
        "https://example.test\n",
        "https://example.test\\",
        " https://example.test",
        "//example.test",
    ] {
        assert!(
            matches!(
                MjmlCompiler::builder().with_social_icon_origin(origin),
                Err(MjmlError::InvalidUrl(_))
            ),
            "{origin:?}"
        );
    }
    let raw = r#"<mjml><mj-body><mj-section><mj-column><mj-social><mj-social-element name="github" href="https://example.test">Code</mj-social-element></mj-social></mj-column></mj-section></mj-body></mjml>"#;
    let html = MjmlCompiler::builder()
        .with_social_icon_origin("https://example.test:8443")?
        .build()?
        .compile(raw)?;
    assert!(
        html.contains("src=\"https://example.test:8443/github.png\""),
        "{html}"
    );
    Ok(())
}

#[test]
fn rejects_malformed_conditional_comments_before_parsing() -> Result<(), MjmlError> {
    for source in ["<!--[if mso", "<![if !mso]", "<![endif]wrong>", "<!--<![endif"] {
        assert!(matches!(compile(source), Err(MjmlError::Parse(_))));
        let compiler = MjmlCompiler::builder()
            .with_partial("comment.mjml", source)?
            .build()?;
        assert!(matches!(
            compiler.compile(&with_include("comment.mjml")),
            Err(MjmlError::Parse(_))
        ));
    }
    let raw = "<mjml><mj-body><mj-raw><!--[if mso]><p>Receipt</p><![endif]--></mj-raw></mj-body></mjml>";
    assert!(compile(raw)?.contains("<!--[if mso]>"));
    Ok(())
}
