use tetherscript::js::{self, JsValue};

#[test]
fn hexadecimal_case_labels_execute() {
    assert_eq!(
        js::eval("let result=0; switch(16777216){case 0x1000000: result=0XfF; break; default: result=-1;} result;").unwrap(),
        JsValue::Number(255.0)
    );
}

#[test]
fn hexadecimal_expressions_and_decimal_literals_coexist() {
    for (source, expected) in [
        ("0xFF + 0X10;", 271.0),
        ("-0x10;", -16.0),
        ("0x1000000 | 0x01;", 16777217.0),
        (".5 + 1.25 + 1e2 + 2E-1 + 0;", 101.95),
    ] {
        assert_eq!(
            js::eval(source).unwrap(),
            JsValue::Number(expected),
            "{source}"
        );
    }
    assert_eq!(
        js::eval("0xFF.toString(16);").unwrap(),
        JsValue::String("ff".into())
    );
}

#[test]
fn hexadecimal_example_runs_through_cli() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/js_hex_literals.js");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .args(["js", script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "hex case matched: 16777216 255"
    );
}
