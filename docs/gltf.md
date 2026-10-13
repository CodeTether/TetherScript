# Native Vulkan glTF/GLB rendering

`gpu.render_gltf(data, options)` renders a **static metallic-roughness PBR view with OPAQUE/MASK/BLEND coverage**
of a glTF 2.0 scene on the explicitly granted Vulkan hardware device. This is
actual GPU rasterization with a depth attachment and fenced image readback—not
a software renderer, browser-engine delegation, or a device-info probe.

## Render the included model

```bash
cargo build --release --features gpu-vulkan --bin tetherscript
./target/release/tetherscript run --grant-gpu 0 --grant-fs . examples/render_gltf.tether
./target/release/tetherscript run --interp --grant-gpu 0 --grant-fs . examples/render_gltf.tether
```

The example loads `examples/gltf_scene.glb`, containing a torus, pedestal and
instanced pillars (2,340 triangles), and writes `artifacts/gltf_scene.png`.
It was generated from geometry—not an image—by `examples/generate_gltf_scene.py`.
The generated model is dedicated to the public domain under CC0.

Pass a different GLB and output path after `--`:

```bash
./target/release/tetherscript run --grant-gpu 0 --grant-fs . examples/render_gltf.tether -- model.glb artifacts/model.png
```

## Language API

```tether
fn main() {
    let source = fs.read("examples/gltf_scene.glb").unwrap()
    let mut options = map()
    options.width = 512
    options.height = 512
    let image = gpu.render_gltf(source, options).unwrap()
    fs.write("artifacts/model.png", image.png).unwrap()
    println(image.backend, image.material_mode, image.triangles)
}
```

The result includes `png` bytes, tightly packed top-to-bottom `rgba` bytes,
`width`, `height`, `triangles`, `backend: "vulkan"`, and
`material_mode: "metallic-roughness-pbr"` (or `unlit`). See [PBR materials](gltf-pbr.md).

Options:
- `width`, `height`: positive integer dimensions, default 256×256.
- `eye`, `target`, `up`: three-number camera vectors. The default camera fits
  world-space scene bounds. `up` defaults to `[0, 1, 0]`.
- `fov`: vertical field of view in degrees, strictly between 1 and 179; default 45.
- `unlit`: set `true` for direct base-color output without PBR/tone mapping.
- `light_direction`, `light_color`, `light_intensity`, `ambient`, `exposure`:
  explicit preview lighting settings; see [PBR lighting](gltf-pbr.md).
- `images`: map of external image URIs to explicitly supplied PNG/JPEG bytes.
  See [base-color textures](gltf-textures.md) for sources, filtering and budgets.
- `buffers`: map of URI strings to supplied bytes (or raw UTF-8 strings). For a
  `.gltf` file, supply each external `.bin` explicitly. The loader never opens
  a filesystem path or network URL from model contents. Base64 data URIs and
  GLB BIN chunks are also supported.

## Supported geometry and material behavior

- GLB v2 framing and glTF 2.0 JSON, with bounds-checked buffers and accessors.
- The selected scene (`scene`, or scene 0), node hierarchy, matrix/TRS transforms,
  quaternion rotation, non-uniform scale, and mesh instancing.
- TRIANGLES primitives, indexed or non-indexed; unsigned 8/16/32-bit indices;
  FLOAT VEC3 positions; interleaved strides/offsets; VEC3/VEC4 `COLOR_0` using
  floats or normalized unsigned byte/short components.
- `baseColorFactor`, vertex colors, PNG/JPEG base-color textures via `TEXCOORD_0`,
  sampler filtering/wrapping and mipmaps, OPAQUE/MASK/BLEND materials and `KHR_materials_unlit`.
  See [coverage and draw ordering](gltf-alpha.md) for compositing semantics and limitations.
  Metallic-roughness, normal, occlusion and emissive channels are evaluated by
  the PBR shader with glTF sidedness and authored or generated normal frames.
- Perspective projection, GPU clipping, interpolation, fragment color conversion
  and depth testing. CPU code loads/transforms the mesh and prepares clip-space
  vertices/normals; Vulkan performs material lighting, rasterization and depth ordering.

Sparse accessors, morph targets,
animation, skinning, and unsupported required extensions return explicit errors.
Bounded Radiance HDR environment lighting is supported; see [IBL](gltf-ibl.md).
Full glTF/PBR-extension conformance, shadows, compressed assets, embedded camera selection,
interactive presentation and animation remain outside this API's supported scope.

## Limits and safety boundaries

The GPU grant's `max_words` limits both pixel count and expanded vertex payload:
by default at most 262,144 pixels (512×512), and 1 MiB of vertex data. Each
dimension is capped at 2,048. A smaller narrowed grant reduces these bounds.
A separate 16 MiB decoded texture/mip limit is attenuated with `max_texture_bytes`;
see [texture bounds](gltf-textures.md). Documents and individual buffers are limited to 16 MiB, combined buffers to
32 MiB across at most 256 buffers, JSON nesting to 128, and scene traversal to 10,000 nodes / depth 64.
Host JSON representation and GPU allocation overhead can exceed payload sizes.

The fixed shaders ship as validated SPIR-V alongside their GLSL sources; shader
compiler tools are not required at runtime. Rebuild them with
`examples/rebuild_gltf_shaders.sh` when changing shader source.
Normal tests exercise loader rejection without hardware. Run actual-device
checks explicitly with:

```bash
cargo test --features gpu-vulkan --test gltf_render -- --ignored --nocapture
```

These grants do not fix unrelated ambient host-tool capability gaps. Driver
waits remain synchronous and are not preempted by VM instruction budgets.