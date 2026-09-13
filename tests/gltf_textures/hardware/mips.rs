//! mips regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn linear_sampling_and_gpu_mips_average_in_linear_light() {
    let model = super::super::support::model();
    uv(&model, &[[0.5, 0.0]; 4], false);
    sampler(&model, "magFilter", 9729);
    let image = render(&model, &options(include_bytes!("../quadrants.png")), BUDGET).unwrap();
    let p = pixel(&image, 32, 32);
    assert!(
        (i32::from(p[0]) - 188).abs() <= 2 && (i32::from(p[1]) - 188).abs() <= 2 && p[2] == 0,
        "{p:?}"
    );
    for filter in [9984, 9985, 9986, 9987] {
        let model = super::super::support::model();
        sampler(&model, "minFilter", filter);
        uv(
            &model,
            &[[0., 0.], [256., 0.], [256., 256.], [0., 256.]],
            false,
        );
        let image = render(&model, &options(include_bytes!("../checker.png")), BUDGET).unwrap();
        let p = pixel(&image, 32, 32);
        assert!((i32::from(p[0]) - 188).abs() <= 3, "filter={filter}: {p:?}");
    }
}
