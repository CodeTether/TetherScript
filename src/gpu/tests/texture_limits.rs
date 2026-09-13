//! Texture storage attenuation is independent of fill/geometry bounds.
use super::*;

#[test]
fn child_texture_grants_cannot_expand() {
    let parent = GpuAuthority::new(0);
    let limits = |n| {
        Value::Map(Rc::new(RefCell::new(HashMap::from([(
            "max_texture_bytes".into(),
            Value::Int(n),
        )]))))
    };
    let child = narrow::grant(&parent, &limits(64)).unwrap();
    assert_eq!(child.max_texture_bytes, 64);
    assert_eq!(child.max_words, parent.max_words);
    assert!(narrow::grant(&child, &limits(65)).is_err());
    assert!(narrow::grant(&parent, &limits(-1)).is_err());
    assert_eq!(
        narrow::grant(&child, &limits(0)).unwrap().max_texture_bytes,
        0
    );
}
