# tetherscript container image.
#
# Default (no args): serves the landing page for https://script.codetether.run/
#   docker run --rm -p 8793:8793 tetherscript
#
# Any args replace the default, so it is still the general runtime:
#   docker run --rm tetherscript --version
#   docker run --rm tetherscript run /examples/hello.tether
#   docker run --rm -it tetherscript repl
#   docker run --rm -i tetherscript lsp
#
# This image PACKAGES a Forgejo-CI-built runtime; it never compiles Rust.
# The runtime is linux/x86_64, the platform of the Forgejo release archive.
#
# 1. Fetch a Forgejo release and verify its checksum chain:
#      tag=browser-preview-timeout-ef4ef0c9a0db
#      base=https://forgejo.quantum-forge.io/CodeTether/TetherScript/releases/download/$tag
#      mkdir -p release-artifacts && cd release-artifacts
#      curl -sSLO "$base/ARCHIVE_SHA256SUMS" && curl -sSLO "$base/tetherscript-linux-x86_64.tar.gz"
#      grep tetherscript-linux-x86_64.tar.gz ARCHIVE_SHA256SUMS | sha256sum -c -
#      tar -xzf tetherscript-linux-x86_64.tar.gz && sha256sum -c SHA256SUMS
# 2. Build from the repository root (tag with the site and runtime revisions):
#      docker build -t registry.quantum-forge.net/tetherscript/tetherscript-site:<site-rev>-rt-<runtime-rev> .
#
# release-artifacts/ must hold tetherscript, tetherscript-browser-host,
# SOURCE_REVISION, FEATURES and SHA256SUMS from that verified archive.

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Directory holding the verified CI runtime (override with --build-arg RUNTIME_DIR=...).
ARG RUNTIME_DIR=release-artifacts

# Runtime provenance, kept inside the image for audits.
COPY ${RUNTIME_DIR}/SOURCE_REVISION ${RUNTIME_DIR}/FEATURES ${RUNTIME_DIR}/SHA256SUMS /usr/local/share/tetherscript/
COPY ${RUNTIME_DIR}/tetherscript ${RUNTIME_DIR}/tetherscript-browser-host /usr/local/bin/

# General-runtime payload, in the locations the published image has always used.
COPY examples /examples
COPY README.md LICENSE-MIT /usr/local/share/tetherscript/

# Landing page. With /app as the working directory, site/serve.tether serves site/.
COPY site /app/site

RUN useradd --system --uid 10001 --home /app tetherscript \
    && chown -R tetherscript:tetherscript /app

USER tetherscript
WORKDIR /app
EXPOSE 8793

# Same command as the documented local run: tetherscript run --grant-fs site site/serve.tether
ENTRYPOINT ["tetherscript"]
CMD ["run", "--grant-fs", "site", "site/serve.tether"]
