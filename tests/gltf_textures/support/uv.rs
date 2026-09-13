//! Rewrite UV buffer data while preserving position/index bytes.
use super::*;
pub fn uv(model: &Value, values: &[[f32; 2]; 4], normalized: bool) {
    let mut payload = Vec::new();
    for point in values {
        for value in point {
            if normalized {
                payload.extend_from_slice(&((*value * 65535.) as u16).to_le_bytes());
            } else {
                payload.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    let buffer = element(field(model, "buffers"), 0);
    let Value::Str(uri) = field(&buffer, "uri") else {
        panic!("uri")
    };
    let raw = decode_base64(uri.split_once(',').unwrap().1);
    let mut all = raw[..48].to_vec();
    all.extend_from_slice(&payload);
    all.extend_from_slice(&raw[80..]);
    let encoded = encode_base64(&all);
    set(
        &buffer,
        "uri",
        text(&format!("data:application/octet-stream;base64,{encoded}")),
    );
    set(&buffer, "byteLength", Value::Int(all.len() as i64));
    let views = field(model, "bufferViews");
    set(
        &element(views.clone(), 1),
        "byteLength",
        Value::Int(payload.len() as i64),
    );
    set(
        &element(views, 2),
        "byteOffset",
        Value::Int((48 + payload.len()) as i64),
    );
    let a = element(field(model, "accessors"), 1);
    set(
        &a,
        "componentType",
        Value::Int(if normalized { 5123 } else { 5126 }),
    );
    set(&a, "normalized", Value::Bool(normalized));
}
