use shimmyjinja::try_render_chat_template;

#[test]
fn unsupported_constructs_are_named() {
    for (name, source) in [
        ("slice", "{{ 'abc'[::0] }}"),
        ("namespace", "{{ namespace(1) }}"),
        ("ns.x", "{% set ns.x = 1 %}"),
        ("split", "{{ 'abc'.split('') }}"),
        ("tojson", "{{ 'abc'|tojson(indent=4) }}"),
        ("raise_exception", "{{ raise_exception('bad') }}"),
        ("strftime_now", "{{ strftime_now('%Q') }}"),
        ("bogus", "{{ 'a'|bogus }}"),
        ("bogus", "{{ 'a' is bogus }}"),
        ("bogus", "{{ bogus() }}"),
        ("bogus", "{{ 'a'.bogus() }}"),
        ("bogus", "{% if false %}{{ bogus() }}{% endif %}"),
        ("bogus", "{% bogus %}"),
        ("@", "{{ 3@ }}"),
        ("endif", "{% endif %}"),
    ] {
        let typed = shimmyjinja::render_strict(source, &[], &Default::default());
        assert!(matches!(typed, Err(shimmyjinja::StrictError::Parse(_)
            | shimmyjinja::StrictError::Render(_))), "{source}");
        let result = try_render_chat_template(source, &[]);
        assert!(matches!(&result, Err(e) if e.to_lowercase().contains(name)), "{source}: {result:?}");
    }
}
