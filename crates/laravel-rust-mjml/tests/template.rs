//! Integration tests for transactional email templates.

use laravel_rust_mjml::{EmailTemplate, EmailTheme, MjmlCompiler, MjmlError};

#[test]
fn theme_defaults_are_neutral() {
    let theme = EmailTheme::default();
    assert_eq!(theme.background_hex(), "#f8fafc");
    assert_eq!(theme.surface_hex(), "#ffffff");
    assert_eq!(theme.text_hex(), "#0f172a");
    assert_eq!(theme.muted_hex(), "#475569");
    assert_eq!(theme.accent_hex(), "#0f172a");
    assert_eq!(theme.accent_text_hex(), "#ffffff");
    assert_eq!(theme.border_hex(), "#e2e8f0");
}

#[test]
fn validates_hex_colors_for_every_setter() -> Result<(), MjmlError> {
    let theme = EmailTheme::default()
        .background("#ABC")?
        .surface("#000001")?
        .text("#123")?
        .muted("#123456")?
        .accent("#FfF")?
        .accent_text("#001122")?
        .border("#345")?;
    assert_eq!(theme.background_hex(), "#ABC");
    assert_eq!(theme.surface_hex(), "#000001");
    assert_eq!(theme.text_hex(), "#123");
    assert_eq!(theme.muted_hex(), "#123456");
    assert_eq!(theme.accent_hex(), "#FfF");
    assert_eq!(theme.accent_text_hex(), "#001122");
    assert_eq!(theme.border_hex(), "#345");

    for invalid in [
        "fff",
        "#ffff",
        "#ffffff00",
        "#g00",
        "#fff;background:url(https://example.test)",
        "#fff\"",
    ] {
        let theme = EmailTheme::default();
        for result in [
            theme.clone().background(invalid),
            theme.clone().surface(invalid),
            theme.clone().text(invalid),
            theme.clone().muted(invalid),
            theme.clone().accent(invalid),
            theme.clone().accent_text(invalid),
            theme.border(invalid),
        ] {
            assert!(matches!(result, Err(MjmlError::InvalidColor(value)) if value == invalid));
        }
    }
    Ok(())
}

#[test]
fn escapes_text_and_attributes_through_rendering() -> Result<(), MjmlError> {
    let payload = r#"<script>alert(1)</script> & " onclick="handle()" ' "#;
    let url = r#"https://example.com/?a=" onclick="handle()"&b=2"#;
    let template = EmailTemplate::new(payload, payload)
        .with_preheader(payload)
        .with_paragraph(format!("before\u{1}\u{ffff}after {payload}"))
        .with_cta(payload, url)
        .with_footer(payload);
    let source = template.to_mjml()?;
    assert!(source.contains("&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot; onclick=&quot;"));
    assert!(source.contains(r#"href="https://example.com/?a=&quot; onclick=&quot;handle()&quot;&amp;b=2""#));
    assert!(source.contains("beforeafter"));
    assert!(!source.contains(['\u{1}', '\u{ffff}']));

    let rendered = template.render()?;
    // Text nodes escape `<script>` to `&lt;script&gt;`; double-quoted attributes escape `"` to `&quot;`
    // so neither an injected `<script>` element nor an injected `onclick` attribute can be created.
    assert!(
        rendered.html.contains(
            r#"<title>&lt;script&gt;alert(1)&lt;/script&gt; &amp; " onclick="handle()" ' </title>"#
        )
    );
    assert!(
        rendered
            .html
            .contains(r#"href="https://example.com/?a=&quot; onclick=&quot;handle()&quot;&amp;b=2""#)
    );
    assert!(
        rendered.html.contains(
            r#"aria-label="<script>alert(1)</script> &amp; &quot; onclick=&quot;handle()&quot; ' ""#
        )
    );
    assert!(!rendered.html.contains("><script>"), "{}", rendered.html);
    assert!(rendered.html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(rendered.text.contains(payload));
    assert!(rendered.text.contains(url));

    // Verify with CSS inlining disabled as well (raw mrml output).
    let no_inline = MjmlCompiler::builder().with_inline_css(false).build()?;
    let raw = template.render_with(&no_inline)?;
    assert!(!raw.html.contains("><script>"), "{}", raw.html);
    assert!(
        raw.html
            .contains(r#"href="https://example.com/?a=&quot; onclick=&quot;handle()&quot;&amp;b=2""#)
    );
    Ok(())
}

#[test]
fn validates_absolute_http_links_at_render_time() {
    for url in [
        "javascript:alert(1)",
        "data:text/html,test",
        "file:///receipt",
        "/receipt",
        "//example.test",
        "https:example.test",
        "https:///example.test",
        "https://",
        "https://example.test\r\n/receipt",
        "https://example.test\u{7f}",
        " https://example.test",
        "https://example.test\\receipt",
    ] {
        let template = EmailTemplate::new("Receipt", "Paid").with_cta("Receipt", url);
        assert!(
            matches!(template.to_mjml(), Err(MjmlError::InvalidUrl(_))),
            "{url:?}"
        );
        assert!(
            matches!(template.render(), Err(MjmlError::InvalidUrl(_))),
            "{url:?}"
        );
    }
    for url in [
        "http://example.test/receipt",
        "HTTPS://example.test/receipt?copy=1",
    ] {
        assert!(
            EmailTemplate::new("Receipt", "Paid")
                .with_cta("Receipt", url)
                .render()
                .is_ok()
        );
    }
}

#[test]
fn renders_plain_text_and_only_a_caller_supplied_footer() -> Result<(), MjmlError> {
    let template = EmailTemplate::new("Receipt", "Paid")
        .with_preheader("Receipt available")
        .with_paragraph("First paragraph.")
        .with_paragraph("Second paragraph.")
        .with_cta("View receipt", "https://example.com/receipts/42")
        .with_theme(EmailTheme::default().accent("#036")?);
    let mjml = template.to_mjml()?;
    assert!(mjml.contains("<mj-preview>Receipt available</mj-preview>"));
    assert!(!mjml.contains("<mj-divider"));
    let email = template.render()?;
    assert_eq!(email.subject, "Receipt");
    assert!(email.html.contains("Receipt available"));
    assert!(email.html.contains("#036"));
    assert_eq!(
        email.text,
        "Paid\n\nFirst paragraph.\n\nSecond paragraph.\n\nView receipt: https://example.com/receipts/42"
    );
    let with_footer = template.with_footer("Keep this for your records.");
    assert!(with_footer.to_mjml()?.contains("<mj-divider"));
    let rendered = with_footer.render()?;
    assert!(rendered.html.contains("Keep this for your records."));
    assert!(rendered.text.ends_with("\n\nKeep this for your records."));
    Ok(())
}

#[test]
fn uses_a_caller_supplied_compiler() -> Result<(), MjmlError> {
    let compiler = MjmlCompiler::builder().with_max_input_bytes(1)?.build()?;
    assert!(matches!(
        EmailTemplate::new("Receipt", "Paid").render_with(&compiler),
        Err(MjmlError::InputTooLarge { max_bytes: 1, .. })
    ));
    Ok(())
}
