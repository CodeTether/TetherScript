# Generated HDR fixtures

`studio.hdr` and `sunset.hdr` are deterministic synthetic 256×128 Radiance RGBE
environments generated entirely by `../generate_ibl_environments.py`. They are
not downloaded panoramas and contain no third-party imagery.

- `studio.hdr`: a dark studio with neutral, blue and warm light panels.
- `sunset.hdr`: a warm horizon and a compact bright sun against a cool sky.

Both generated assets are dedicated to the public domain under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
The generator is retained as the source/provenance of these fixtures.

Use `examples/render_ibl.tether` with the installed Forgejo-built runtime and
explicit filesystem/GPU grants. See [IBL options and limits](../../docs/gltf-ibl.md).
Successful hardware rendering is recorded separately from loader-only CI tests.
