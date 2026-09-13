# Native glTF base-color textures

The opt-in `gpu-vulkan` backend renders PNG/JPEG base-color textures through
`gpu.render_gltf`. Texture sampling is performed by Vulkan on the granted GPU;
there is no CPU rasterizer fallback. Core metallic-roughness PBR channels are now supported; see [PBR](gltf-pbr.md).
MASK/BLEND coverage is supported; see [transparency](gltf-alpha.md). Animation,
transmission and full PBR extensions remain separate work.

## Run a textured GLB

```bash
cargo build --release --features gpu-vulkan --bin tetherscript
./target/release/tetherscript run --grant-gpu 0 --grant-fs . examples/render_gltf.tether -- examples/gltf_textured.glb artifacts/textured.png
```

`examples/gltf_textured.glb` embeds a PNG checkerboard with an orientation band
and lettering. `examples/gltf_textured_jpeg.glb` embeds a JPEG gradient.
`examples/generate_textured_gltf.py` regenerates these CC0 geometry/image assets;
Pillow is only needed for regeneration, not building or running tetherscript.

## Image sources and UVs

- GLB/glTF `images[].bufferView` plus `mimeType`.
- Base64 `data:image/png` and `data:image/jpeg` URIs.
- External URIs supplied explicitly as bytes in `options.images`. No image URI
  causes filesystem or network I/O. The extension is not trusted: encoded
  signatures and any declared MIME type must agree.
- `TEXCOORD_0` as FLOAT VEC2 or normalized unsigned byte/short VEC2, with the same
  vertex count as POSITION. Other texture coordinate sets and texture-info
  extensions such as `KHR_texture_transform` are currently rejected.
- Image row zero and UV `(0, 0)` are top-left, following glTF's convention.

For external resources:

```tether
fn main() {
    let source = fs.read("examples/gltf_textured.gltf").unwrap()
    let mut options = map()
    let mut buffers = map()
    buffers["gltf_textured.bin"] = fs.read("examples/gltf_textured.bin").unwrap()
    let mut images = map()
    images["gltf_checker.png"] = fs.read("examples/gltf_checker.png").unwrap()
    options.buffers = move buffers
    options.images = move images
    let image = gpu.render_gltf(source, options).unwrap()
    fs.write("artifacts/textured-external.png", image.png).unwrap()
}
```

## Sampling and color

All glTF minification filter modes, nearest/linear magnification, repeat,
mirrored-repeat, and clamp-to-edge are supported. Absent sampler fields default
to linear magnification, linear/trilinear minification, and repeat wrapping.
Mipmapped filters generate the full mip chain using GPU linear blits.

Base-color images use `R8G8B8A8_SRGB` GPU storage. Vulkan decodes sRGB before
filtering; the fragment shader multiplies sampled linear color by baseColorFactor
and vertex color/preview lighting, then emits linear display RGB for Vulkan
blending and sRGB attachment conversion. Texture
alpha is ignored for OPAQUE materials and contributes to MASK/BLEND coverage. Normal, metallic-roughness, occlusion and emissive channels
now use the PBR path, with color-role-specific texture formats.

## Bounds and lifecycle

The GPU grant has a separate `max_texture_bytes` limit, default **16 MiB**.
It charges the decoded RGBA8 texels for every referenced texture including all
mip levels; repeated uses of the same texture index and color role are cached. A narrowed grant
can lower this limit to zero, but cannot increase it. The untextured path uses
an internal 1×1 white image that is not charged as a user texture.

Other fixed limits: 16 referenced textures, 4096 per image dimension, 16 MiB per
encoded image, codec allocation limits configured to 64 MiB, and 33 MiB of driver-reported
GPU texture-image allocation per render. Staging buffers, CPU representations,
and driver metadata add overhead; this is not a total process-memory quota.
PNG palette, grayscale/alpha, RGB/RGBA, and 16-bit-to-8-bit conversion are
supported. JPEG supports 8-bit RGB/grayscale; CMYK/high-bit-depth and animated PNG
are rejected.

One loader/instance is initialized lazily after an explicit GPU grant and kept
for the process lifetime. Logical devices, image memory, samplers, descriptors,
staging buffers, and commands are still cleaned up per operation after fences.
Changing driver/loader configuration or recovering a cached initialization
failure requires a new process. Driver waits are not VM-preemptible.

Normal CI runs decoder/bounds tests without a GPU. Hardware checks are explicit:

```bash
VK_INSTANCE_LAYERS=VK_LAYER_KHRONOS_validation cargo test --features gpu-vulkan --test gltf_textures -- --ignored --nocapture --test-threads=1
```