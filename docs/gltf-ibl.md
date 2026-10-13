# Explicit HDR image-based lighting

The `gpu-vulkan` backend accepts `options.environment` as explicitly supplied
Radiance HDR bytes. Vulkan compute prepares diffuse irradiance, a
roughness-prefiltered specular environment and a split-sum BRDF lookup table;
the glTF fragment shader combines them with the core metallic-roughness material.
Preparation and rendering use only Vulkan, not an external renderer;
full PBR-extension support remains outside this feature.

## Run the example

Use the canonical installed Forgejo-built `tetherscript` release with `gpu-vulkan`:

```bash
tetherscript run --grant-gpu 0 --grant-fs . examples/render_ibl.tether
tetherscript run --interp --grant-gpu 0 --grant-fs . examples/render_ibl.tether -- examples/environments/sunset.hdr artifacts/ibl-sunset.png
```

The example reads the model and environment through the filesystem capability,
turns off direct lighting, and writes a PNG. The two generated environments are
CC0 fixtures; see [their provenance](../examples/environments/README.md).
Granting filesystem access does not grant GPU access, and full access does not
select a GPU. Vulkan rendering requires `--grant-gpu <index>`.

## Options

- `environment`: in-memory HDR bytes. Omit it for the existing direct/ambient
  lighting path. The loader never resolves a path or URL from this option.
- `environment_rotation`: finite world-space yaw in degrees, default 0;
  rotation wraps modulo 360.
- `environment_intensity`: finite linear radiance multiplier, default 1,
  inclusive range 0–32. Zero suppresses environment lighting.
- `light_intensity`: direct lighting remains independent; use 0 for IBL-only
  comparisons. Exposure and tone mapping still apply to the combined lighting.

## Input and budget boundaries

Only the supported Radiance RGBE orientation/encoding is accepted; malformed
headers, unsupported orientation, legacy run-length encoding, invalid scanlines,
trailing non-whitespace data and nonfinite/excessive radiance return explicit
errors. This is not an EXR loader or a general HDR imaging library. Inputs are
limited to 16 MiB; decoded texels and prepared maps must fit the independent
`max_environment_bytes` grant (16 MiB by default). Narrowing cannot increase it;
zero disables environment input. Driver allocation requirements are checked
against a separate bounded allocation allowance, not just payload estimates.

Preparation and fenced rendering are synchronous. IBL does not add shadows,
transmission, animation, a persistent environment cache or preemptible GPU waits.

## Evidence boundary

Forgejo runs decoder/rejection tests without a GPU. The ignored real-device tests
in `tests/gltf_ibl/hardware.rs` require a Vulkan GPU and must be run explicitly
on an appropriate Forgejo runner. Installing a release and running the example
locally is a separate hardware smoke check, not evidence that CI ran those tests.
