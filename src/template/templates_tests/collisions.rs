//! Caller template names must never be overwritten by the render entry point.
use super::{map, ok, render, string};

#[test]
fn includes_template_named_like_internal_entry_point() {
    let templates = [("__tera_render", string("partial"))];
    let source = "before {% include \"__tera_render\" %} after";
    assert_eq!(
        ok(render(source, map(&[]), &templates)),
        "before partial after"
    );
}

#[test]
fn inherits_from_template_named_like_internal_entry_point() {
    let base = "base {% block content %}default{% endblock content %}";
    let templates = [("__tera_render", string(base))];
    let source = "{% extends \"__tera_render\" %}{% block content %}child{% endblock content %}";
    assert_eq!(ok(render(source, map(&[]), &templates)), "base child");
}

#[test]
fn repeated_internal_name_collisions_preserve_all_templates() {
    let templates = [
        ("__tera_render", string("first")),
        ("__tera_render_", string("second")),
    ];
    let source = "{% include \"__tera_render\" %}/{% include \"__tera_render_\" %}";
    assert_eq!(ok(render(source, map(&[]), &templates)), "first/second");
}
