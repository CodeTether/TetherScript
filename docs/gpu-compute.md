# Bounded Vulkan compute

`gpu.vector_add(left, right)` is the first script-facing numeric GPU operation.
It adds corresponding elements using a fixed Vulkan compute shader and returns
a `Result` containing a new list of floats. Inputs are read-only and unchanged.
There is no CPU arithmetic fallback, arbitrary shader input, or new dependency.

```tether
fn main() {
    let sum = gpu.vector_add([1, -2.5, 3.25], [4, 2, -0.25])?
    println(sum) // [5, -0.5, 3]
}
```

Use the installed executable obtained from Forgejo CI with `gpu-vulkan` enabled:

```bash
tetherscript run --grant-gpu 0 examples/gpu_vector_add.tether
tetherscript run --interp --grant-gpu 0 examples/gpu_vector_add.tether
```

## Numeric contract

- Exactly two equally sized lists of `int` or `float` values are required.
  Booleans, strings, nested lists and `nil` are rejected with an operand/index.
- Values are converted to IEEE binary32 (`f32`) before upload. Integer precision
  beyond 24 significant bits and extra float precision may be lost. This is not
  exact integer arithmetic or a binary64 compute API.
- Nonfinite inputs and values overflowing finite `f32` are rejected before
  driver access. A nonfinite GPU result produces an error naming its index.
- GPU results are widened to the language's floats without host-side addition.
  Subnormal handling and rounding follow the device's Vulkan float rules;
  cross-device bitwise reproducibility is not promised.
- Two empty lists return an empty list without opening a Vulkan device. A
  revoked capability still rejects this no-op.

## Capability and resource boundaries

The existing explicit `--grant-gpu <index>` is required. Neither full access nor
authority headers imply a GPU grant. Hardware selection, attenuation and
revocation are shared with the other GPU methods.

`max_words` counts **both inputs plus output**: `3 * length <= max_words`.
The default 262,144-word grant permits 87,381 elements in each input. A child
grant may lower this bound, never expand it. Bounds are checked before upload
allocation or device access. Storage range and dispatch dimensions are also
checked against the selected device's limits.

Buffers, descriptors, pipeline and command resources are operation-scoped.
Host upload and shader readback have explicit memory dependencies and a fence.
Driver waits are synchronous, not preemptible by the VM instruction budget.
The payload limit is not a total host/VRAM budget; language lists, staging copies
and driver allocation overhead consume additional memory.

## Tests and scope

Driver-free unit tests cover validation, encoding, limits and readback decoding;
`tests/gpu_compute.rs` covers both runtimes and opt-in ignored hardware tests.
The example checks fractional sums and a partial 64-lane workgroup. Reproduce
the embedded shader with `bash examples/rebuild_compute_shaders.sh`.
Matrix multiplication, persistent GPU buffers and asynchronous submission remain
future work. Source/static checks alone do not establish hardware execution.