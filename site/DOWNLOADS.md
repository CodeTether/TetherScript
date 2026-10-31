# tetherscript 1.0 binary distribution

This guide describes the retained **1.0.0** package recipe, not the current
**1.1.0** source version. Archive/checksum assets are not included in this source
checkout. Use the installation commands only with a separately obtained,
verified archive; a GitHub source commit does not publish a binary release.

The website distributes the language as a prebuilt runtime. No Rust toolchain
or source build is needed to install it. The Linux x86_64 archive includes
`tetherscript`, `tetherscript-browser-host`, the MIT license, and build metadata.
Other operating systems and architectures are not packaged here.

## Download and install

Use the website's **Download 1.0** button and **SHA-256 checksums** link. Save
both files in the same directory, then run on Linux x86_64 with glibc >= 2.39:

```sh
sha256sum --check SHA256SUMS
mkdir -p tetherscript-1.0.0
tar -xzf tetherscript-1.0.0-linux-x86_64.tar.gz -C tetherscript-1.0.0
mkdir -p "$HOME/.local/bin"
install -m 755 tetherscript-1.0.0/tetherscript "$HOME/.local/bin/tetherscript"
install -m 755 tetherscript-1.0.0/tetherscript-browser-host "$HOME/.local/bin/tetherscript-browser-host"
export PATH="$HOME/.local/bin:$PATH"
tetherscript --version
```

Expected version: `tetherscript 1.0.0`. Add the PATH export to your shell profile
to keep it in new terminals. Both executables belong in the same directory.
Stop if the checksum fails. Checksums detect corruption; they are not signatures
and do not independently authenticate the publisher. Read BUILD-INFO.json for
the included binaries' hashes and the retained build's provenance.

## Run your first script

Save the website's hello example as `hello.tether`, then run:

```sh
tetherscript check hello.tether
tetherscript run hello.tether
tetherscript run --interp hello.tether
```

Both execution modes print `Hello, tetherscript!`. The archive features are
`gpu-vulkan,openssl-tls,tera`; using GPU/native-browser features additionally
requires suitable hardware, drivers, and a display. The core CLI works headless.

## Build evidence and boundaries

This package uses the retained local 1.0 binaries, not a newly compiled runtime.
Exact-revision Forgejo approval remains unresolved; BUILD-INFO.json describes
that historical build and its limits. Neither this metadata nor the source
version bump establishes a 1.1.0 binary download or public deployment.