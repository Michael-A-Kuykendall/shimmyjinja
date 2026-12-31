use shimmyjinja::{render_strict, StrictError};

#[test]
fn exception_carries_the_template_message() {
    let result = render_strict("{{ raise_exception('roles must alternate') }}", &[], &Default::default());
    assert_eq!(result, Err(StrictError::Render("raise_exception: roles must alternate".into())));
}

#[test]
fn clock_is_injectable_and_utc() {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_721_952_000);
    let render = |source| shimmyjinja::render_strict_at(source, &[], &Default::default(), time);
    assert_eq!(render("{% if strftime_now is defined %}{{ strftime_now('%d %b %Y') }}{% endif %}").unwrap(), "26 Jul 2024");
    assert!(render("{{ strftime_now('%Q') }}").is_err());
    assert!(render("{{ 'x'|tojson(indent=4) }}").unwrap_err().to_string().contains("tojson"));
    assert_eq!(render("{% if false %}{{ 'x'|tojson }}{% endif %}ok").unwrap(), "ok");
}
