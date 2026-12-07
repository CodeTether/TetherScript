# syntax=docker/dockerfile:1.7
# Windows x86_64 cross-build of the tetherscript runtime (core features; no
# OpenSSL or Vulkan), modeled on codetether-agent's docker/release/windows.Dockerfile.
# The Rust toolchain runs inside this container; nothing is compiled on the host.
#
#   docker build -f docker/release/windows.Dockerfile --target artifact \
#     --output type=local,dest=artifacts/release-<version>/windows .
#
# Produces tetherscript.exe and tetherscript-browser-host.exe for
# x86_64-pc-windows-gnu via mingw-w64. The core build has no required
# dependencies, so no OpenSSL, Vulkan SDK, or other native libraries are needed.
FROM rust:1.97.1-bookworm AS builder

WORKDIR /build

RUN apt-get update && apt-get install -y --no-install-recommends \
        mingw-w64 \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add x86_64-pc-windows-gnu
ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY examples ./examples

# Cache mounts keep the registry and target directory across builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,id=tetherscript-windows-bookworm-rust1971,target=/build/target,sharing=locked \
    cargo build --locked --release --target x86_64-pc-windows-gnu --bins && \
    mkdir -p /artifacts && \
    cp target/x86_64-pc-windows-gnu/release/tetherscript.exe \
       target/x86_64-pc-windows-gnu/release/tetherscript-browser-host.exe /artifacts/

FROM scratch AS artifact

COPY --from=builder /artifacts/tetherscript.exe /tetherscript.exe
COPY --from=builder /artifacts/tetherscript-browser-host.exe /tetherscript-browser-host.exe
