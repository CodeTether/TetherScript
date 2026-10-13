//! Tests for the optional fourth `tera_render` argument: named templates that
//! enable `{% include %}`, `{% extends %}`, and `{% import %}` of macro files.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{ResultValue, Value};

mod collisions;

fn string(value: &str) -> Value {
    Value::Str(Rc::new(value.into()))
}

fn map(entries: &[(&str, Value)]) -> Value {
    let entries = entries.iter().map(|(k, v)| ((*k).to_string(), v.clone()));
    Value::Map(Rc::new(RefCell::new(HashMap::from_iter(entries))))
}

fn render(source: &str, context: Value, templates: &[(&str, Value)]) -> ResultValue {
    let args = [string(source), context, Value::Bool(false), map(templates)];
    let Value::Result(result) = super::render(&args).unwrap() else {
        panic!("tera_render must return Result");
    };
    result.as_ref().clone()
}

fn ok(result: ResultValue) -> String {
    match result {
        ResultValue::Ok(Value::Str(output)) => output.to_string(),
        ResultValue::Err(error) => panic!("render should succeed: {error}"),
        _ => panic!("render should produce a string"),
    }
}

#[test]
fn includes_named_template() {
    let source = "a {% include \"partial.html\" %} b";
    let context = map(&[("value", string("x"))]);
    let templates = [("partial.html", string("[{{ value }}]"))];
    assert_eq!(ok(render(source, context, &templates)), "a [x] b");
}

#[test]
fn imports_macro_from_another_template() {
    let macros = "{% macro greet(name) %}Hi {{ name }}{% endmacro greet %}";
    let templates = [("macros.html", string(macros))];
    let source = "{% import \"macros.html\" as m %}{{ m::greet(name=\"Bob\") }}";
    assert_eq!(ok(render(source, map(&[]), &templates)), "Hi Bob");
}

#[test]
fn non_string_template_source_is_named() {
    let ResultValue::Err(error) = render("", map(&[]), &[("bad.html", Value::Int(1))]) else {
        panic!("non-string template must fail");
    };
    assert!(error.contains("bad.html"), "{error}");
}
