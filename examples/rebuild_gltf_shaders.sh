#!/usr/bin/env bash
# Reproduce the embedded SPIR-V; not a runtime dependency of tetherscript.
set -euo pipefail
cd "$(dirname "$0")/.."
for source in src/gpu/render/shaders/preview.vert src/gpu/render/shaders/preview.frag src/gpu/render/shaders/environment.comp; do
  glslc --target-env=vulkan1.0 -O "$source" -o "$source.spv"
  spirv-val --target-env vulkan1.0 "$source.spv"
done
sha256sum src/gpu/render/shaders/*.spv
