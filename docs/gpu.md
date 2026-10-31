# Explicit native GPU access

The `gpu-vulkan` feature adds a Vulkan-backed hardware capability. It is optional:
the default language build still has no required third-party dependencies and
does not load a GPU driver. The feature uses `ash` for Vulkan ABI bindings rather
than reimplementing the driver's FFI declarations.

## Build and grant

```bash
cargo build --release --features gpu-vulkan --bin tetherscript
./target/release/tetherscript run --grant-gpu 0 examples/gpu_probe.tether
./target/release/tetherscript run --interp --grant-gpu 0 examples/gpu_probe.tether
```

`--grant-gpu <index>` selects one hardware adapter. Indices refer to Vulkan's
enumeration after excluding CPU/software devices. There is **no software
fallback** if the selected hardware is unavailable. The grant is supported by
`run` and legacy file invocation. Embedding hosts can explicitly install
`gpu::GpuAuthority::new(index)` through either runtime's `grant` API.

GPU authority is **not** implied by `--access-mode full` or a script's authority
header. Without the flag/host grant, `gpu` is undefined. Without the build feature,
the CLI rejects `--grant-gpu` with a named feature error. Standalone launchers do
not currently parse this new grant flag; permissions are not baked into scripts.

This gates the new native GPU API, not arbitrary host execution. It is not an OS
sandbox and does not close the existing ambient `process_*`/`fs_*` capability
gaps documented in the repository.

## Script operations

```tether
fn main() {
    let info = gpu.info().unwrap()
    println(info.name, info.backend, info.api_version)

    // Fill 16 u32 words on the GPU and return the 64 readback bytes.
    let bytes = gpu.fill(16, 287454020).unwrap()
    println(bytes.len())

    let mut limits = map()
    limits.max_words = 64
    let smaller = gpu.narrow(limits)
    assert(smaller.fill(65, 0).is_err(), "child limit")
    gpu.revoke()
    assert(smaller.fill(0, 0).is_err(), "revocation reaches children")
}
```

- `gpu.info()` returns the selected adapter's name, hardware-only index, vendor
  and device IDs, raw driver version, Vulkan API version, and payload limit.
- `gpu.fill(word_count, pattern)` submits `vkCmdFillBuffer`, records a
  transfer-to-host memory barrier, waits for a fence, and reads coherent mapped
  memory. The CPU does not generate the returned pattern. The pattern must be
  an integer in `0..=4294967295`; counts must be non-negative integers.
- `gpu.vector_add(left, right)` adds equally sized numeric lists with a fixed
  Vulkan compute shader. See [numeric compute](gpu-compute.md) for f32 semantics.
- The default maximum is **262,144 words / 1 MiB of payload per operation**.
  Driver allocations/metadata can exceed payload size. This is not a total
  process/VRAM budget. A zero-count fill is an empty no-op without driver access.
- `gpu.narrow(limits)` is expressed with a tetherscript map as above.
  It can only lower limits; it cannot select another adapter or expand access.
  `max_texture_bytes` independently narrows the default 16 MiB texture/mip budget.
  Normal capability revocation applies to the grant and its children.

The loader/instance is initialized lazily and retained for the process lifetime.
Logical devices, buffers, images, memory, command pools, and fences have
operation-scoped lifetimes and Rust cleanup paths. There are no raw pointers,
arbitrary shaders, register access, or device-file handles exposed to scripts.
Driver waits are synchronous: VM instruction budgets do not preempt them, and
this interface does not promise a hard wall-time deadline or driver isolation.

## Scope and verification

The capability now also exposes `gpu.render_gltf(data, options)` for static
OPAQUE/MASK/BLEND glTF/GLB previews with actual Vulkan rasterization and depth testing.
See [native glTF rendering](gltf.md) for examples, supported geometry, camera
options, PNG output, and explicit limitations. PNG/JPEG base-color textures are
supported; see [textures](gltf-textures.md). Core metallic-roughness PBR is supported (see [materials](gltf-pbr.md)); it is not full glTF/PBR-extension or animation support, a general Vulkan binding, or CUDA. Persistent script-owned
GPU buffers and asynchronous submission remain future work.

Normal tests do not require hardware. Run the opt-in real-device test explicitly:

```bash
cargo test --features gpu-vulkan --test gpu_capability -- --ignored --nocapture
```

The example's byte assertions target the little-endian NVIDIA/Vulkan host. Other
hosts need a Vulkan loader and hardware ICD; `nvidia-smi` alone does not establish
that graphics access is available inside a container or remote session.