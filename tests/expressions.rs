use shimmyjinja::{try_render_chat_template as render, ChatMessage};

#[test]
fn listed_expressions() {
    let messages = ["a", "b", "c"].map(|s| ChatMessage {role: "user".into(), content: s.into()});
    for (line, source, want) in [
        ("q17:18", "{% for m in messages[::-1] %}{{ m.content }}{% endfor %}", "cba"),
        ("q17:18", "{% for m in messages[2::-2] %}{{ m.content }}{% endfor %}", "ca"),
        ("q17:18", "{{ messages[1:3:2]|length }}", "1"),
        ("q17:22", "{{ 'aé🙂'[:2] }}", "aé"),
        ("q17:22", "{{ 'abc'[-1::-1] }}", "cba"),
        ("q17:22", "{{ 'abc'[:-1:-1] }}", ""),
        ("q17:22", "{{ 'abcd'[-10:10:2] }}", "ac"),
        ("q17:17,32", "{% set ns = namespace(i=1, ok=true) %}{% for m in messages %}{% if ns.ok %}{% set ns.i = ns.i + 1 %}{% endif %}{% endfor %}{{ ns.i }}", "4"),
        ("q06:48", r"{{ ('a</think>\n\nb'.split('</think>')|last).lstrip('\n') }}", "b"),
        ("q06:49", r"{{ ('a\n</think>b'.split('</think>')|first).rstrip('\n') }}", "a"),
        ("q06:54", "{{ ' a '.strip() }}", "a"),
        ("q06:55", "{{ 'abcba'.strip('ab') }}", "c"),
        ("q17:45", "{{ ' a '.lstrip() }}", "a "),
        ("q17:46", "{{ ' a '.rstrip() }}", " a"),
        ("q17:47", "{{ ' a  b '.split()|last }}", "b"),
    ] {
        assert_eq!(render(source, &messages).unwrap(), want, "{line}: {source}");
    }
    for source in ["{{ messages[::0] }}", "{{ 'x'.split('') }}", "{% set x.a = 2 %}"] {
        assert!(render(source, &messages).is_err(), "{source}");
    }
}
