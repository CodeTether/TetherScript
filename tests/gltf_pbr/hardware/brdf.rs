//! brdf hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn dielectric_and_metallic_roughness_match_reference_brdf() {
    for (metal, rough) in [(0., 0.3), (0., 0.85), (1., 0.3), (1., 0.85)] {
        let model = model();
        let opts = options();
        let p = pbr(&model);
        set(&p, "baseColorFactor", json("[0.6,0.2,0.05,1]"));
        set(&p, "metallicFactor", number(metal));
        set(&p, "roughnessFactor", number(rough));
        let image = call(&model, &opts).unwrap();
        assert_rgb(
            pixel(&image),
            sample([0.6, 0.2, 0.05], metal, rough, [0., 0., 1.], [0., 0., 1.]),
        );
    }
}
