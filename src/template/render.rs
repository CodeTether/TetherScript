//! Tera-backed rendering enabled by the optional `tera` feature.

use std::rc::Rc;

use crate::value::{ResultValue, Value};

pub(super) fn call(args: &[Value]) -> Result<Value, String> {
    let result = arguments(args).and_then(|(source, context, autoescape, templates)| {
        let context = super::convert::context(context)?;
        let mut tera = tera::Tera::default();
        let mut all = super::templates::collect(templates)?;
        let main_name = super::templates::main_name(&all);
        all.push((main_name.clone(), source.to_string()));
        tera.add_raw_templates(all).map_err(describe)?;
        // Every name ends with "", so the empty suffix enables escaping for all
        // registered templates; no suffixes disables it everywhere.
        tera.autoescape_on(if autoescape { vec![""] } else { Vec::new() });
        tera.render(&main_name, &context).map_err(describe)
    });
    Ok(Value::Result(Rc::new(match result {
        Ok(output) => ResultValue::Ok(Value::Str(Rc::new(output))),
        Err(error) => ResultValue::Err(error),
    })))
}

type Arguments<'a> = (&'a str, &'a Value, bool, Option<&'a Value>);

/// Flattens a Tera error and its cause chain into one message so callers see
/// the real reason (missing variable, unknown template) rather than only
/// "Failed to render '__tera_render'".
fn describe(error: tera::Error) -> String {
    let mut message = format!("tera_render: {error}");
    let mut source = std::error::Error::source(&error);
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = std::error::Error::source(cause);
    }
    message
}

fn arguments(args: &[Value]) -> Result<Arguments<'_>, String> {
    let [Value::Str(source), context, rest @ ..] = args else {
        return Err("tera_render: expected template string and context map".into());
    };
    match rest {
        [] => Ok((source, context, true, None)),
        [Value::Bool(autoescape)] => Ok((source, context, *autoescape, None)),
        [Value::Bool(autoescape), templates] => Ok((source, context, *autoescape, Some(templates))),
        [_] | [_, _] => Err("tera_render: autoescape must be bool".into()),
        _ => Err("tera_render: expected 2 to 4 arguments".into()),
    }
}
