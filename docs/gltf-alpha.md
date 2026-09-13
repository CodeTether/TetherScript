# Native glTF cutouts and transparency

`gpu.render_gltf` supports all three core glTF alpha modes on Vulkan:

- **OPAQUE** ignores material, vertex and texture alpha. Surviving fragments
  write color and depth as fully opaque.
- **MASK** multiplies baseColorFactor alpha, COLOR_0 alpha (when present), and
  base-color texture alpha. Coverage strictly below `alphaCutoff` is discarded.
  The default cutoff is 0.5. Equality survives; a zero cutoff also keeps zero
  coverage, as specified by glTF. Cutoff must be finite and nonnegative; values
  above one intentionally mask everything. Surviving fragments write opaque
  color and depth. Discarded fragments write neither.
- **BLEND** uses the same multiplied coverage for straight-alpha source-over.
  Depth testing remains enabled, but transparent fragments do not write depth.
  Zero-coverage fragments are discarded as an optimization.

Core factor ranges and texture bounds are unchanged. Unknown alpha mode strings
and invalid cutoff values return explicit errors before device allocation.
`doubleSided`, normal maps, and other supported PBR channels retain their behavior.

## Run the installed example

```bash
cd /home/riley/TetherScript
mkdir -p artifacts
tetherscript run --grant-gpu 0 --grant-fs . examples/render_gltf.tether -- examples/gltf_alpha_scene.glb artifacts/alpha.png
```

The CC0 scene combines an opaque PBR sphere, a masked texture, and overlapping
red/cyan translucent panels. It contains 536 triangles. Its source is
`examples/generate_alpha_scene.py` (Pillow is only needed to regenerate fixtures).
Use `--interp` before the script path to exercise the reference backend.

## Draw order and depth

The CPU preserves the input order of opaque and masked triangles and submits
them first. Blended triangles are then stably sorted back-to-front by centroid
depth along the active camera's forward vector—not by radial distance from
the camera. Equal-depth ties retain source order. Adjacent equal-material
triangles can share a draw call without changing that order.

The GPU uses separate pipeline states for solid/cutout and blended geometry.
Both test against the opaque/cutout depth buffer. Only the solid/cutout state
writes depth. Transparent source alpha is combined with destination alpha using
`srcA + dstA * (1 - srcA)`; RGB uses `srcRGB * srcA + dstRGB * (1 - srcA)`.

## Color-space contract

Blending is **not performed on sRGB-encoded bytes**. The color attachment is
RGBA8 sRGB with hardware linearization/encoding. Fragment shaders emit linear
display RGB; Vulkan linearizes the destination, blends, and converts once to
sRGB for image storage/readback. Texture alpha and vertex alpha remain linear.
Half-red over opaque blue therefore produces approximately `[188, 0, 188]`,
not `[128, 0, 128]`.

Lit PBR materials retain their per-material exposure and Reinhard tone mapping
before this display-linear composition. Unlit materials bypass tone mapping.
This is a defined preview compositing model, **not HDR scene-radiance blending**.
The background remains opaque, so exported PNG/RGBA alpha is 255; transparency
is visible through the composition rather than a transparent output background.

## Limitations

Centroid sorting is deterministic but cannot solve intersecting triangles,
cyclic overlap, or all per-pixel ordering cases. Coplanar blended surfaces use
source order, so their result can change if that order changes. This is not
order-independent transparency and it does not split intersecting geometry.

Alpha blending is not physical transmission, refraction, colored absorption,
or glass. Those material extensions remain unsupported, along with IBL,
shadows, animation, and skinning. MASK uses ordinary texture mipmaps, not
coverage-preserving alpha mip generation or alpha-to-coverage antialiasing.

## Developer checks

The installed application can render the example without Cargo. Developers can
also run the explicit GPU tests from a source checkout:

```bash
VK_INSTANCE_LAYERS=VK_LAYER_KHRONOS_validation cargo test --features gpu-vulkan --test gltf_alpha -- --ignored --nocapture --test-threads=1
```

These cover linear composition, the three alpha sources, cutoff boundaries,
mask depth behavior, transparent sorting, disabled transparent depth writes,
opaque occlusion, zero coverage, and lit PBR blending. Normal CPU tests cover
ordering and state construction without requiring a GPU.