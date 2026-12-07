# tetherscript 1.1 binary distribution

This guide describes the published **1.1.1** release. The archive is built by
Forgejo CI from the exact source revision recorded in `BUILD-INFO.json`; the
website hosts the verified archive and checksums, and the Forgejo release page
(<https://forgejo.quantum-forge.io/CodeTether/TetherScript/releases/tag/v1.1.1>)
is the canonical source for the same assets.

The website distributes the language as a prebuilt runtime. No Rust toolchain
or source build is needed to install it. The Linux x86_64 archive includes
`tetherscript`, `tetherscript-browser-host`, the source revision, the feature
list, and build metadata. Other operating systems and architectures are not
packaged here.

## Download and install

Use the website's **Download 1.1** button and **SHA-256 checksums** link. Save
both files in the same directory, then run on Linux x86_64 with glibc >= 2.35:

```sh
sha256sum --check SHA256SUMS
mkdir -p tetherscript-1.1.1
tar -xzf tetherscript-1.1.1-linux-x86_64.tar.gz -C tetherscript-1.1.1
mkdir -p "$HOME/.local/bin"
install -m 755 tetherscript-1.1.1/tetherscript "$HOME/.local/bin/tetherscript"
install -m 755 tetherscript-1.1.1/tetherscript-browser-host "$HOME/.local/bin/tetherscript-browser-host"
export PATH="$HOME/.local/bin:$PATH"
tetherscript --version
```

Expected version: `tetherscript 1.1.1`. Add the PATH export to your shell profile
to keep it in new terminals. Both executables belong in the same directory.
Stop if the checksum fails. Checksums detect corruption; they are not signatures
and do not independently authenticate the publisher. Read BUILD-INFO.json for
the archive's checksum, the included binaries' hashes, and the exact-revision
build provenance.

## Windows (build from source)

No prebuilt Windows binary ships with this release; the archive above is Linux
x86_64 only. On Windows 10/11 x86_64, install the published tag from source.
The core build has no required dependencies, so it needs no OpenSSL, Vulkan
SDK, or other native libraries.

1. Install the Rust toolchain: run `winget install Rustlang.Rustup` (or download
   `rustup-init.exe` from <https://rustup.rs>). Rust's default MSVC toolchain
   needs the Visual Studio Build Tools with the "Desktop development with C++"
   workload for its linker. Open a new terminal so `%USERPROFILE%\.cargo\bin`
   is on `PATH`. Edition 2024 needs a current stable toolchain; CI builds with
   1.97.1.
2. Install the runtime, pinned to the published tag:

```powershell
cargo install --locked --git https://github.com/CodeTether/TetherScript --tag v1.1.1
```

3. Optionally install the browser-host companion from the same tag:

```powershell
cargo install --locked --git https://github.com/CodeTether/TetherScript --tag v1.1.1 tetherscript-browser-host
```

4. Verify:

```powershell
tetherscript --version
```

Expected version: `tetherscript 1.1.1`. This install does not enable the
`gpu-vulkan`, `openssl-tls`, `actix-web`, `native-window`, or `tera` features;
they are opt-in cargo features that need their native libraries. Scripts,
examples, and the `check`, `run`, and `repl` commands work as on Linux.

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

The archive was built by `.forgejo/workflows/release.yml` on Forgejo against
the exact source revision: formatting, file limits, Clippy, the test suite, doc
tests and rustdoc all gated that revision with Rust 1.97.1 before publication.
`BUILD-INFO.json` records the revision, the Forgejo run, and every checksum.
GPU hardware smoke tests are recorded separately after installation; CI does
not claim hardware execution. Neither this metadata nor the release establishes
full runtime alias safety or sandbox isolation, and this is not a crates.io
publication.
