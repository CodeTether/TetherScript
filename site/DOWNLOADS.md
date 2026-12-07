# tetherscript 1.1 binary distribution

This guide describes the published **1.1.1** release. The Linux x86_64 archive is
built by Forgejo CI from the exact source revision recorded in `BUILD-INFO.json`;
the Windows x86_64 zip is cross-compiled with `docker/release/windows.Dockerfile`
(`x86_64-pc-windows-gnu` via mingw-w64, core features only). The website hosts the
verified archives and checksums, and the Forgejo release page
(<https://forgejo.quantum-forge.io/CodeTether/TetherScript/releases/tag/v1.1.1>)
is the canonical source for the same assets. Other operating systems and
architectures are not packaged.

## Linux x86_64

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
and do not independently authenticate the publisher. The archive features are
`gpu-vulkan,openssl-tls,tera`; GPU/native-browser features additionally need
suitable hardware, drivers, and a display. The core CLI works headless.

## Windows

Windows 10/11 x86_64 ships as a zip of the core runtime: `tetherscript.exe` and
`tetherscript-browser-host.exe`, with no GPU, TLS, Actix, native-window or tera
features. Use the website's **Windows zip** and **SHA-256 checksums** links, or
download `tetherscript-1.1.1-windows-x86_64.zip` and `WINDOWS-ARCHIVE_SHA256SUMS`
from the release page, then in PowerShell:

```powershell
# In the folder holding both downloads:
(Get-Content WINDOWS-ARCHIVE_SHA256SUMS).Split(" ")[0] -eq (Get-FileHash tetherscript-1.1.1-windows-x86_64.zip -Algorithm SHA256).Hash.ToLower()
Expand-Archive tetherscript-1.1.1-windows-x86_64.zip -DestinationPath "$env:USERPROFILE\tetherscript-1.1.1"
New-Item -ItemType Directory -Force "$env:USERPROFILE\.local\bin" | Out-Null
Copy-Item "$env:USERPROFILE\tetherscript-1.1.1\tetherscript*.exe" "$env:USERPROFILE\.local\bin\"
$env:Path = "$env:USERPROFILE\.local\bin;$env:Path"
tetherscript --version
```

The checksum line prints `True` when the archive matches; stop otherwise. Expected
version: `tetherscript 1.1.1`. To keep the directory on `PATH` in new terminals:

```powershell
[Environment]::SetEnvironmentVariable("Path", "$env:USERPROFILE\.local\bin;" + [Environment]::GetEnvironmentVariable("Path", "User"), "User")
```

This zip was not built by Forgejo CI: it was cross-compiled in Docker on the
maintainer's machine, and `BUILD-INFO.json` records its hashes and source
revision. The executables were verified as PE32+ x86-64 but not executed before
publication; report anything unexpected.

### Building from source instead

A from-source install tracks the published tag and enables nothing extra either
(core build, so no OpenSSL, Vulkan SDK, or other native libraries):

1. Install Rust: run `winget install Rustlang.Rustup` (or download `rustup-init.exe`
   from <https://rustup.rs>). Rust's default MSVC toolchain needs the Visual Studio
   Build Tools with the "Desktop development with C++" workload for its linker.
   Open a new terminal so `%USERPROFILE%\.cargo\bin` is on `PATH`; edition 2024
   needs a current stable toolchain (CI uses 1.97.1).
2. `cargo install --locked --git https://github.com/CodeTether/TetherScript --tag v1.1.1`
3. Optionally, the browser-host companion:
   `cargo install --locked --git https://github.com/CodeTether/TetherScript --tag v1.1.1 tetherscript-browser-host`
4. `tetherscript --version` prints `tetherscript 1.1.1`.

## Run your first script

Save the website's hello example as `hello.tether`, then run:

```sh
tetherscript check hello.tether
tetherscript run hello.tether
tetherscript run --interp hello.tether
```

Both execution modes print `Hello, tetherscript!`. The core CLI works headless.

## Build evidence and boundaries

The Linux archive was built by `.forgejo/workflows/release.yml` on Forgejo against
the exact source revision: formatting, file limits, Clippy, the test suite, doc
tests and rustdoc all gated that revision with Rust 1.97.1 before publication.
`BUILD-INFO.json` records the revision, the Forgejo run, the Windows cross-build,
and every checksum. GPU hardware smoke tests are recorded separately after
installation; CI does not claim hardware execution. Neither this metadata nor the
release establishes full runtime alias safety or sandbox isolation, and this is
not a crates.io publication.
