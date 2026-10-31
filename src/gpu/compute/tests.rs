//! Numeric layout and validation without a Vulkan loader or device.
use super::*;
mod invalid;
mod numeric;
fn list(values: Vec<Value>) -> Value {
    Value::List(Rc::new(RefCell::new(values)))
}
#[test]
fn packed_inputs_and_zero_output_use_the_combined_budget() {
    let args = [
        list(vec![Value::Int(2), Value::Float(-0.5)]),
        list(vec![Value::Float(3.5), Value::Int(4)]),
    ];
    let (count, bytes) = params::encode(&args, 6).unwrap();
    assert_eq!(count, 2);
    let words: Vec<_> = bytes
        .chunks_exact(4)
        .map(|b| f32::from_ne_bytes(b.try_into().unwrap()))
        .collect();
    assert_eq!(words, [2.0, -0.5, 3.5, 4.0, 0.0, 0.0]);
    assert!(params::encode(&args, 5)
        .unwrap_err()
        .contains("grant limit 5"));
}
#[test]
fn empty_inputs_and_same_list_do_not_need_exclusive_borrows() {
    let empty = [list(vec![]), list(vec![])];
    let authority = GpuAuthority::new(usize::MAX);
    let Value::List(result) = invoke(&authority, &empty).unwrap() else {
        panic!("list expected")
    };
    assert!(result.borrow().is_empty());
    let input = list(vec![Value::Int(1)]);
    assert_eq!(params::encode(&[input.clone(), input], 3).unwrap().0, 1);
}
#[test]
fn root_limit_counts_all_three_vectors() {
    let maximum = GpuAuthority::new(0).max_words;
    let input = list(vec![Value::Int(0); maximum / 3]);
    assert!(params::encode(&[input.clone(), input], maximum).is_ok());
    let input = list(vec![Value::Int(0); maximum / 3 + 1]);
    assert!(params::encode(&[input.clone(), input], maximum)
        .unwrap_err()
        .contains("grant limit"));
}
