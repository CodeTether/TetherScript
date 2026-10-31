//! Binary32 conversion and nonfinite readback diagnostics.
use super::*;
#[test]
fn conversion_rounds_to_f32_and_decoding_rejects_overflow() {
    let (_, bytes) = params::encode(
        &[
            list(vec![Value::Int(16_777_217)]),
            list(vec![Value::Int(0)]),
        ],
        3,
    )
    .unwrap();
    assert_eq!(
        f32::from_ne_bytes(bytes[..4].try_into().unwrap()),
        16_777_216.0
    );
    let values = decode::values(&(-2.5_f32).to_ne_bytes()).unwrap();
    assert!(matches!(values[0], Value::Float(n) if n == -2.5));
    for number in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        assert!(decode::values(&number.to_ne_bytes())
            .unwrap_err()
            .contains("result[0]"));
    }
}
