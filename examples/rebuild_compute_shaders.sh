#!/usr/bin/env bash
# Reproduce fixed compute kernels; these tools are not runtime dependencies.
set -euo pipefail
cd "$(dirname "$0")/.."
source=src/gpu/compute/shaders/vector_add.comp
glslc --target-env=vulkan1.0 -O "$source" -o "$source.spv"
spirv-val --target-env vulkan1.0 "$source.spv"
sha256sum "$source.spv"