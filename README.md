# tetherscript

[![crates.io](https://img.shields.io/crates/v/tetherscript.svg)](https://crates.io/crates/tetherscript)
[![crates.io downloads](https://img.shields.io/crates/d/tetherscript.svg)](https://crates.io/crates/tetherscript)
[![docs.rs](https://img.shields.io/docsrs/tetherscript.svg)](https://docs.rs/tetherscript)

tetherscript is a dynamically typed, ownership-aware language for **Rust-like
application development without a Rust rebuild for every application edit**.
Write services, business logic, websites, portable tools, and agent workflows
using familiar Rust-style syntax, then run the source with the installed runtime.

The runtime is implemented in Rust, with a reference interpreter and a default
bytecode VM. Scripts still need parsing and, on the VM, bytecode compilation;
the benefit is removing the Rust compiler/linker from the normal script-edit
loop, not promising zero startup cost or Rust-equivalent performance.

The package, library, and binary are named `tetherscript`.

The long-term goal is to compete in the space served by Zig: standalone native
tools, predictable deployment, cross-compilation, and direct native interoperability.
Rust remains the runtime implementation and an embedding option. tetherscript
can replace Rust in application code without replacing Rust underneath it.
Dynamic typing and the documented ownership/security limits still apply.

## Edit application logic, not the Rust host

Run a multi-file application with the installed runtime:

```bash
tetherscript check examples/plugin_modules/controller.tether
tetherscript run examples/plugin_modules/controller.tether
```

For an existing Rust/Actix application, `PluginHost::load_file` links imported
helpers, and `ActixPlugin::from_file` can reload the full dependency graph when
those helpers change. Rejected reloads retain the last working graph, including
for new workers. Integrating or upgrading the Rust host still requires a Rust
build; subsequent supported script-only edits do not.

See [multi-file application plugins](docs/plugin-modules.md) for the pricing
example, reload behavior, execution limits, and deployment boundaries. Existing
applications are not migrated automatically by installing the language runtime.

## CLI scripts and standalone launchers

Run a script with command-line arguments:

```bash
tetherscript run examples/cli_args.tether -- --name Riley
```

Inside the script, `env_args()` returns the process arguments passed after the
script path or after `--`:

```tether
fn main() {
    let args = env_args()
    println("argc", args.len())
    for arg in args { println("arg", arg) }
}
```

Build a standalone launcher executable that embeds the `.tether` source and runs
it with the bytecode VM:

```bash
tetherscript build examples/cli_args.tether -o mycli
./mycli --name Riley
```

The built launcher forwards its own process arguments to `env_args()`. It is a
self-contained runner for the script; internally it compiles the embedded source
to tetherscript bytecode on startup before VM execution.

## Local packages and modules

Create a package and run it from its root or any nested directory:

```bash
tetherscript new hello
cd hello
tetherscript run
tetherscript check
```

Packages use a dependency-free `tetherscript.json` manifest:

`tetherscript init [directory]` remains available for initializing `.` or a named directory.

```json
{
  "schema": 1,
  "package": {
    "name": "hello",
    "version": "0.1.0",
    "entry": "src/main.tether"
  }
}
```

Modules are file-relative, explicitly exported, and isolated behind a namespace:

```tether
// math.tether
fn add(left, right) { left + right }
export add
```

```tether
// main.tether
import "./math.tether" as math

fn main() {
    println(math.add(20, 22))
}
```

Imports must name `.tether` files inside the package root. Cycles, duplicate
bindings, duplicate exports, missing exports, and package-root escapes are
reported before ownership analysis or execution. The current package foundation
is local-only; remote registries, dependency downloads, and lockfiles are not yet
implemented.

Standalone `build` currently rejects imported entry files until module bundling
is added, rather than producing a launcher with unresolved imports.

## Web built-ins

Primitives for HTTP services, all in-tree with no dependency and no feature flag:
routing, JWT, cookies, signed sessions, CSRF, password hashing, CSPRNG helpers,
UUIDs, base32, form and multipart bodies, header/auth extraction, MIME types,
ETags and cache control, HTTP dates, HTML templating with Tera-style inheritance,
input validation, rate limiting, SSE framing, and structured logging.

```tether
// A parameterized route. Note the escaped braces: `{` opens an interpolation
// hole, so an Actix-style pattern is written `\{code\}`.
let params = route_match("/api/short-urls/\{code\}", req.path)?
if params != nil {
    return handler(req, params.code)
}
```

Security behaviour is deliberate and asserted by tests: `template_render` escapes
by default, `jwt_verify` chooses the algorithm rather than trusting the token's
`alg`, signature comparisons are constant-time, `cookie_serialize` rejects header
injection in every attribute, and `log_json` writes to stderr so a log line cannot
corrupt an HTTP body on stdout.

See [`docs/web-builtins.md`](docs/web-builtins.md) for the full surface and its
limits.

## Database capability

Database access is framework-neutral. Hosts implement
[`QueryHandler`](src/database/query_handler.rs), wrap it in
[`DatabaseAuthority`](src/database/authority.rs), and grant it as `db` through
`PluginHost`. The contract depends on neither Actix nor a database driver:

```rust,ignore
let database = DatabaseAuthority::new(SqlxQueryHandler::new(pool, runtime));
host.grant("db", Rc::new(database));
```

Scripts remain SQL-first and supply parameters separately:

```tether
let rows = db.query(
    "SELECT id, name FROM users WHERE id = $1",
    [request.params.id],
)?
```

An adapter may use SQLx, another Rust client, or an application repository.
Drivers remain outside tetherscript, preserving the library's zero-dependency
core. The granted database role defines the SQL permissions available to the
script.

### Native PostgreSQL client

Scripts reach SQL through the `db` capability, granted from the CLI:

```bash
tetherscript run --grant-db postgres://user:pass@localhost:5432/app app.tether
```

The connection is established before the script starts, so a bad URL fails
immediately. Without the grant, `db` is undefined and the script fails closed.

A host adapter no longer has to supply the driver. `tetherscript::postgres`
speaks the PostgreSQL v3 wire protocol directly over TCP, so the zero-dependency
core now includes a real client:

```rust,no_run
use tetherscript::postgres::{Config, Connection};
use tetherscript::value::Value;

let mut connection = Connection::connect(&Config {
    host: "127.0.0.1".into(),
    port: 5432,
    user: "tsuser".into(),
    password: "pencil".into(),
    database: "tsdb".into(),
    tls: false,
})?;
// `query` binds parameters, so untrusted values never enter the SQL text.
let rows = connection.query("SELECT name FROM users WHERE id = $1", &[Value::Int(1)])?;
```

Rows decode to a list of maps keyed by column name. Text-format fields become
the closest scalar: `t`/`f` to bool, numeric strings to int or float, SQL `NULL`
to `nil`, everything else to str.

Authentication covers trust, cleartext `password`, legacy `md5`, and
SCRAM-SHA-256. HMAC-SHA-256, PBKDF2, and MD5 are implemented in-tree on the
existing SHA-256 and verified against the published RFC 4231, RFC 6070,
RFC 1321, and RFC 7677 vectors.

Scripts reach it through the `db` capability. `PostgresHandler` implements
`QueryHandler`, so a host grants it and a `.tether` script queries with bound
parameters:

```tether
let rows = db.query("SELECT id, name FROM users WHERE id = $1", [id])?
```

`db` is undefined unless granted, so scripts get no ambient database access. See
`examples/db_capability.rs` for the host and `examples/db_capability.tether` for
the script.

Transactions pin one pooled connection for their lifetime:

```tether
db.begin()?
db.query("UPDATE accounts SET balance = balance - $1 WHERE id = $2", [30, 1])?
db.commit()?
```

Current limits, before you depend on it:

- **TLS is opt-in**, via `?sslmode=require` and the `openssl-tls` feature.
  Without both, connections are cleartext.
- **Parameters bind as text.** `query` uses `Parse`/`Bind`, so values never enter
  the SQL string, but the server infers each type. str, int, float, bool, and nil
  are supported. `simple_query` takes no parameters, so untrusted input belongs in
  `query`.
- **Text-format decoding**, so exact SQL types need an explicit cast.
- **Synchronous, pooled connections.** Queries lease from a small pool; a
  transaction pins one. There is no async or multi-threaded execution.

Wire-level tests run against a real server and are skipped unless
`TETHERSCRIPT_PG_TEST_URL` is set. See `tests/postgres_live.rs` and
`tests/db_capability_live.rs`.

See [`docs/postgres-client.md`](docs/postgres-client.md) for the full contract.

## Actix Web plugin beta

The optional `actix-web` feature registers a sandboxed tetherscript hook as an
Actix route while Actix retains ownership of networking, middleware, routing,
and deployment:

```toml
[dependencies]
actix-web = "=4.11.0"
tetherscript = { version = "=0.1.0-alpha.31", features = ["actix-web"] }
```

```rust,no_run
use actix_web::{http::Method, App};
use tetherscript::actix_web::ActixPlugin;

let source = r#"fn handle(request) {
    let response = map()
    response.status = 200
    response.body = "hello from tetherscript"
    return response
}"#;
let plugin = ActixPlugin::builder("/hello", Method::GET, source).build()?;
let app = App::new().configure(|config| plugin.configure(config));
# Ok::<_, tetherscript::actix_web::ActixPluginError>(app)
```

Scripts receive request method, path, query, headers, route parameters, and
body. Responses may set status, headers, and string, byte, or `nil` bodies.
Execution runs through Actix's blocking pool with one cached runtime per thread.

Use `host_factory` to grant narrow Rust capabilities backed by repositories or
database pools. The standalone demo composes the host-neutral database contract
with a SQLx adapter; Actix does not own or define that contract. Scripts receive
no ambient database, filesystem, network, or subprocess authority.

File-backed controllers support file-relative imports and validated hot reload of
the full dependency graph. Rejected edits retain the last working graph, even for
new workers; see [multi-file plugins](docs/plugin-modules.md).

```rust,no_run
# use actix_web::http::Method;
# use tetherscript::actix_web::ActixPlugin;
let plugin = ActixPlugin::from_file("/agent", Method::POST, "agent.tether")
    .hot_reload(true)
    .build()?;
# Ok::<_, tetherscript::actix_web::ActixPluginError>(plugin)
```

This integration is an invite-only beta. Pin exact crate versions, place Actix
authentication, payload limits, rate limits, and timeouts in front of plugin
routes, grant least-privilege capabilities, and deploy with a rollback path.
See [`examples/actix-web-demo`](examples/actix-web-demo) for a complete project.

## Status

The current version is `1.1.1`, published as
[v1.1.1](https://forgejo.quantum-forge.io/CodeTether/TetherScript/releases/tag/v1.1.1)
on Forgejo: Linux x86_64 binaries built by Forgejo CI from the exact source
revision, plus a Windows x86_64 zip cross-compiled in Docker (not CI). The
[landing page](https://script.codetether.run/) serves both with checksums; see
[site/README.md](site/README.md) for local hosting and
[release evidence](site/VALIDATION.md#release-111-real-platform-upload-then-live-deployment).
crates.io publication and GitHub release assets remain undone.
Native HTTP/HTTPS request timing is documented in
[`docs/http-server-timeouts.md`](docs/http-server-timeouts.md).

tetherscript currently includes:

- A tree-walking interpreter used as the reference runtime.
- A stack-based bytecode VM targeting the same observable semantics, with local
  slots for function parameters and locals plus constant-pool deduplication.
- An experimental, tetherscript-owned SSA-like IR for straight-line functions,
  with structural verification and `tetherscript inspect --ir <file>` output.
  Native machine-code generation is not part of this initial slice.
- Script CLI arguments via `env_args()` for `tetherscript run <file> -- [args...]`.
- Standalone executable launchers via `tetherscript build <file.tether> -o <output>`.
- Dynamic values: integers, floats, booleans, strings, lists, maps, functions,
  native functions, `nil`, and `Result`.
- Variables, lexical scopes, functions, closures, recursion, `if`/`else`,
  `while`, and `for x in iterable` loops.
- Runtime ownership tracking with explicit `move` and use-after-move errors.
- Static ownership analysis in `check` and before execution on both backends,
  rejecting obvious use-after-move, move-while-borrowed, and shared-vs-mutable
  conflicts for simple identifier borrows.
- `Result` values and `?` propagation for expected failures.
- Method calls on built-in values.
- JSON parsing/encoding implemented in-tree.
- Optional Tera-compatible rendering from tetherscript maps with `tera_render`
  when built with `--features tera`.
- Blocking HTTP client helpers, a blocking HTTP/1.1 handler server, and a
  native cached static-file server.
- Experimental browser primitives for parsing small HTML fragments, applying
  simple CSS rules, computing block layout, and rendering deterministic text
  display lists.
- A dependency-free JavaScript host for those browser primitives, with `document`,
  `window`, selectors, attributes, inline `<script>` execution, text/attribute
  mutation, basic DOM tree mutation APIs, synchronous DOM events,
  `location`/`navigator` globals, `this`, `typeof`, function expressions,
  classic `for` loops for NodeList-style iteration, and deterministic
  timers, microtasks, Promise reactions, `await`, route-backed module imports,
  `fetch`, and `XMLHttpRequest` lifecycle draining after scripts.
- Browser JavaScript compatibility for common production bundle constructs used
  by Vite/React login flows, including arrow functions, classes, optional
  chaining, nullish coalescing, dynamic import, spread/rest, template literals,
  regex route matching, Promise adoption, and XHR response fields.
- Native page script startup tolerates unavailable optional assets without
  disabling origin/CORS checks; see [resource diagnostics](docs/browser-resource-errors.md).
- Native browser-agent APIs for agent validation workflows, including page
  loading from provided HTML, external resource registration, resource
  validation, stylesheet/script inlining, classic and module script execution,
  route-backed static module import loading, default ESM import/export
  rewriting, dynamic `import()` resolution/rejection, DOM assertions,
  screenshots/traces, production debug reports, HAR-style network exports,
  source-mapped runtime error locations and
  generated async/module stack frames, unhandled promise rejection reporting,
  React root/render/hydration diagnostics, classified runtime exceptions with
  separate CORS and route-abort categories, computed-style plus layout evidence
  for rendered elements,
  React-style controlled form interaction coverage, fetch/XHR server-cookie
  propagation, redirect following, CORS preflight validation, credential modes,
  routed page-resource loading for auth flows, routed top-level navigation for
  `location`, anchor, and form commits, and explicit tests that reject external
  browser engines and remote-control drivers as required browser backends.
- DOM/event parity coverage now includes composed shadow-root event paths that
  bubble through the host chain with inspectable `composedPath()` output.
- Element child collections now behave live for `children` and `childNodes`
  after DOM mutation.
- Document-wide collections now behave live for `getElementsBy*` calls and
  named HTMLCollections such as `document.forms`.
- DOM click defaults now include label activation, native anchor `location`
  updates, browser-shaped `form.submit()` versus `requestSubmit()` behavior,
  and submitter-specific `requestSubmit(submitter)` form data.
- WPT-like browser fixtures now cover DOM events, Selectors API, Fetch/CORS,
  module scripts, CSS/layout, timers/microtasks, Web Storage, HTML tree
  construction, form defaults, navigation history, context storage/cookies,
  keyboard/pointer interaction, focus order, and file upload/download behavior,
  realtime channels, permissions/media APIs, and dialog/clipboard behavior,
  frames/window messaging, security policy, viewport/media state, canvas/WebGL, and accessibility
  snapshots, service workers/cache storage, IndexedDB, selection,
  screenshots/visual diff, and page trace/persistence behavior, including
  negative/error cases, through `cargo test --test browser_wpt_like`.
- SMTP sending support.
- Standard tools for filesystem, process, environment, path, time, Base64,
  SHA-256, and URL parsing.
- A self-hosting agent TUI example with hot reload, persistent conversation
  state, and a source-check gate for agentic self-improvement.
- A Rust plugin host for loading tetherscript source and calling named hooks.
- A line-oriented, interpreter-backed REPL with persistent bindings.
- A stdio LSP server providing lexer/parser diagnostics and full-text sync.
  Completions, hovers, and navigation are supplied by the VSCode extension;
  the standalone Rust LSP handlers are not yet connected to the stdio server.
- Execution-scoped runtime checks for explicit `&`/`&mut` acquisitions on lists,
  maps, strings, and bytes in both backends, with temporary statement/condition
  and iterable loan scopes. See [scope and limitations](docs/runtime-borrows.md).

Embedding remains a first-class use case: tetherscript source is editable and
inspectable, while a Rust host can remain responsible for trust, capabilities,
auditing, and resource budgets.

## Compiler architecture

The interpreter defines observable language semantics. The native compiler track
keeps those semantics in a tetherscript-owned pipeline rather than making LLVM the
language's architectural boundary:

```text
.tether source -> AST -> Tether IR -> machine IR -> native object -> executable
```

Today, Tether IR lowers and verifies straight-line functions with constants,
bindings, dynamic arithmetic and comparisons, explicit moves, named calls, and
returns. Inspect it with:

```bash
tetherscript inspect --ir examples/ir_arithmetic.tether
```

Control-flow lowering, optimization passes, machine IR, register allocation,
object emission, and cross-compilation are roadmap work. The existing `build`
command creates a standalone bytecode launcher; it does not yet emit native code.

## Quick start

From a local checkout (Rust edition 2024 toolchain required):

```bash
cargo install --path .

cargo build --release

# Run with the bytecode VM (default)
./target/release/tetherscript run examples/hello.tether
./target/release/tetherscript run examples/fib.tether

# Run with the reference interpreter
./target/release/tetherscript run --interp examples/hello.tether
./target/release/tetherscript run --interp examples/fib.tether

# Inspect the frontend / compiler output
./target/release/tetherscript inspect --tokens   examples/hello.tether
./target/release/tetherscript inspect --ast      examples/hello.tether
./target/release/tetherscript inspect --ir       examples/ir_arithmetic.tether
./target/release/tetherscript inspect --bytecode examples/hello.tether
./target/release/tetherscript inspect --bytecode-visual examples/fib.tether

# Serve LSP over stdio for editors
./target/release/tetherscript lsp
```

## Bytecode visualizer

The default `run` command compiles source into bytecode and executes it on the
stack VM. The visualizer makes that pipeline inspectable:

```bash
./target/release/tetherscript inspect --bytecode-visual examples/fib.tether
```

Example output:

```text
bytecode visualizer
chunk main
  names (2)
    n000 = fib
    n001 = main
  code (6)
    0000  MakeFn(0)
    0001  DefLet(0, false)
    0002  MakeFn(1)
    0003  DefLet(1, false)
    0004  Nil
    0005  Return
  chunk p000 fn fib(n)
    code (22)
      0000  GetName(0)
      0001  Const(0)
      0002  Lt
      0003  JumpIfFalse(4) -> 0008
      ...
```

Use `--bytecode` for the raw debug dump and `--bytecode-visual` for teaching,
reviews, and understanding how source maps to VM instructions.

## Language example

```kl
fn fib(n) {
    if n < 2 {
        return n
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    println(fib(10))
}
```

## Operators

Arithmetic (`+ - * / %`), comparison (`== != < > <= >=`), short-circuit logic
(`&& || !`), and the full bitwise set (`& | ^ ~ << >>`) with Rust's precedence:
`|` binds loosest, then `^`, then `&`, then the shifts, all tighter than a
comparison.

`&` means two different things, and position alone disambiguates them:

```tether
let borrowed = &xs        // prefix: borrow
let masked   = flags & 3  // infix:  bitwise AND
```

Bitwise operators take integers only. `bool & bool` is rejected rather than
treated as a non-short-circuiting `&&`, because that spelling is almost always a
mistyped `&&`. `>>` is arithmetic and preserves the sign bit. A shift count of 64
or more is a named error rather than a silent mask or a panic.

See [`examples/bitwise.tether`](examples/bitwise.tether).

## Sockets

TCP and UDP are owned, move-only resources behind explicit capability grants:

```bash
tetherscript run --grant-tcp 127.0.0.1:8080 server.tether
tetherscript run --grant-udp '*' dns_client.tether
```

```tether
let socket = resource.udp_bind("127.0.0.1", 0)?
socket.send_to("ping", "127.0.0.1", peer_port)?
let datagram = socket.recv_from(1024)?   // { bytes, from }
```

A grant is a repeatable list of `host`, `host:port`, or `*` patterns. TCP and UDP
are granted separately: a UDP grant does not authorize TCP. Sockets are **denied
by default** — with no grant, `resource.tcp_listen`, `resource.tcp_connect`, and
`resource.udp_bind` fail with a message naming the flag that would allow them.
`--access-mode full` grants both. UDP sends re-check the destination, so a socket
bound under a narrow grant cannot be reused to reach an address outside it.

See [`examples/udp_echo.tether`](examples/udp_echo.tether).

## HTTP and HTTPS

tetherscript ships with blocking HTTP/1.1 clients and servers. Plain listeners
are exposed as `http_serve`:

```kl
fn handle(req) {
    let resp = map()
    resp.status = 200
    resp.body = "hello from tetherscript\n"
    return resp
}

fn main() {
    http_serve(8787, handle)
}
```

The handler receives a request map with `method`, `path`, `query`, `headers`, and
`body`. It may return either a string, sent as `200 text/plain`, or a map with
optional `status`, `headers`, and `body`.

The default core has no third-party dependencies. Build with
`--features openssl-tls` to add in-process OpenSSL HTTPS:

```bash
cargo build --release --features openssl-tls
```

The optional transport requires TLS 1.2 or newer, loads the host platform's
trust anchors, and verifies both the certificate chain and hostname. It backs
`http_get`, `http_head`, `http_post`, `http_request`, the scoped `http`
capability, provider capabilities, and Vault requests. No `openssl` executable
is launched at runtime. Without the feature, an HTTPS request returns a clear
feature-required error while plain HTTP remains available.

To serve HTTPS, pass a PEM certificate chain and private key as language values.
Loading them through a scoped `fs` capability keeps file authority explicit:

```kl
fn handle(req) {
    let response = map()
    response.status = 200
    response.body = "secure hello\n"
    return response
}

fn main() {
    let certificates = fs.read("fullchain.pem")?
    let private_key = fs.read("private-key.pem")?
    https_serve(8443, certificates, private_key, handle)
}
```

The first certificate must be the leaf; any following certificates are sent as
its intermediate chain. The server rejects malformed PEM and mismatched keys
before binding the port. `examples/https_server.tether` renders a secure-context
status page suitable for checking the browser's address-bar security indicator.
A real trusted indicator requires all of the following:

1. The leaf certificate's `subjectAltName` contains the exact browser hostname.
2. `fullchain.pem` contains the leaf followed by every required intermediate.
3. The issuing root CA is trusted by the browser or operating system.
4. The page is opened through `https://` using that exact hostname.

A self-signed certificate that has not been explicitly trusted cannot produce a
genuine trusted indicator; bypassing a browser warning is not verification.

For static sites, `http_serve_static(port, root_dir)` preloads files through the
granted `fs` capability and serves precomputed responses from native Rust without
calling a tetherscript handler per request:

```kl
fn main() {
    http_serve_static(8788, "dist")
}
```

Run it with a filesystem grant scoped to the site root:

```bash
./target/release/tetherscript run --grant-fs examples/content_site \
  examples/static_site_server_native.tether
```

## Standard tools

The runtime includes standard tools exposed as built-ins, including:

- `json_parse`, `json_encode`, `json_encode_pretty`
- `http_get`, `http_head`, `http_post`, `http_request`, `http_serve`,
  `https_serve`, `http_serve_static`
- `browser_parse_html`, `browser_parse_css`, `browser_styles`,
  `browser_query_selector`, `browser_text_content`, `browser_snapshot`,
  `browser_layout`, `browser_display_list`, `browser_render`
- `js_eval`, `browser_eval_js`, `browser_run_scripts`,
  `browser_compatibility_report`
- `smtp_send`
- `fs_read`, `fs_write`, `fs_exists`, `fs_list`, `fs_mkdir`, `fs_stat`,
  `fs_remove`, `fs_rename`, `fs_copy`
- `process_run`, `process_args`, `process_pid`, `process_platform`,
  `process_arch`, `process_list`, `process_kill`
- `tui_size`, `tui_render`, `tui_present`, `tui_read_event`,
  `tui_clear`, `tui_cursor`, `tui_alt_screen`, `tui_move_to`
- `stdio_read`, `stdio_write`, `stdio_write_err`, `jsonrpc_request`,
  `jsonrpc_response`, `jsonrpc_error`, `jsonrpc_notify`
- `env_get`, `cwd`, `chdir`
- `path_join`, `path_dirname`, `path_basename`, `path_extname`,
  `path_normalize`, `path_resolve`, `path_sep`
- `time_now_ms`, `sleep_ms`
- `sha256_hex`, `base64_encode`, `base64_decode`, `url_parse`

See [`docs/standard-tools.md`](docs/standard-tools.md) for more detail. See
[`docs/agent-tui.md`](docs/agent-tui.md) for the user-land agent TUI pattern.
Provider grants can also be bootstrapped from CodeTether-style Vault KV v2
secrets with `--grant-provider-vault <provider-id>`.
For local agent-style runs, `--access-mode full` grants the current directory
and auto-loads a default provider from Vault first, then local environment
fallback unless `CODETETHER_DISABLE_ENV_FALLBACK=1` is set.

## Terminal coding workbench

`examples/coding_tui.tether` is a modular, terminal-only editor with project
browsing, line edits/undo, guarded saving, explicit check/run, and default-on Vulkan
glTF previews displayed as truecolor terminal cells. It uses the installed
runtime, not a native window. The `./kv` launcher creates a Vault role token and
loads `api_key` and `base_url` from the explicitly configured `KV_PROVIDER_PATH`;
it does not yet send AI requests. See [the workbench guide](docs/coding-tui.md)
for startup, commands, security boundaries, and reproducible tests.

## Agentic self-improvement

`examples/agent_tui.tether` is the reference self-hosting agent loop. It is a
real `.tether` script, not a built-in Rust agent: the model can inspect the
workspace, call file tools, edit the TUI source, and let the runner hot-reload
the changed script in the same terminal process.

The improvement guarantee is deliberately narrow and testable. tetherscript does
not claim that an agent can prove every self-edit is globally better. Instead,
the TUI guarantees that a self-edit is not accepted for reload unless the edited
source passes the project's source check:

```text
agent edits examples/agent_tui.tether
-> TUI detects the source changed at a turn boundary
-> TUI runs: tetherscript check <script>
-> passing candidate reloads
-> failing candidate restores the previous source and keeps running
```

This makes self-improvement an acceptance-gated workflow rather than an
unbounded rewrite loop. The regression coverage in `tests/agent_tui.rs` includes
both the successful self-reload path and an invalid self-edit that must be
rejected, restored, and prevented from writing a reload marker.

## Plugin embedding

tetherscript can be embedded as a local plugin language. A Rust host can load
tetherscript source, grant host-provided authority, and call named functions as
hooks.

This is the intended boundary:

```text
Rust host / agent system -> tetherscript hook -> granted host capability -> structured result
```

See [`docs/tetherscript-and-codetether.md`](docs/tetherscript-and-codetether.md)
for the CodeTether integration model.

## Editor support

A VSCode extension lives in [`editor/vscode/`](editor/vscode/). It provides syntax
highlighting, connects VSCode to `tetherscript lsp` for live lex/parse diagnostics,
and understands local modules. It completes import paths and exported namespace
members, inserts namespace-preserving auto imports, diagnoses invalid imports and
exports, provides module hovers, and navigates from imports or qualified members to
their source files.

## Design principles

- **Dynamic types** — no type annotations are required.
- **Rust-like syntax** — `fn`, `let`, `let mut`, braces, `&`, `&mut`, `move`,
  and expression-oriented blocks.
- **Checked ownership** — static analysis rejects obvious move/borrow violations
  before execution, with runtime use-after-move checks as a backstop. Dynamic
  `&`/`&mut` acquisitions are checked by heap identity while their execution
  scope is active; escaped loan provenance and implicit mutation are not tracked.
- **Copy scalars, move heap values** — scalar values remain usable after `move`;
  lists/maps/strings transfer ownership.
- **Recoverable errors** — `Result` and `?` handle expected failure; `panic` is
  for bugs.
- **Embeddable host boundary** — host effects should flow through explicit host
  integration rather than unreviewable shell glue.
- **Zero-dependency core** — default features compile the language using only
  the Rust standard library. Third-party integrations must be explicit optional
  features or separate examples/adapters.
- **No dependency masquerading as implementation** — compatibility crates such
  as Tera remain opt-in while native language facilities are implemented in-tree.

## Native GPU capability

GPU hardware access is opt-in and explicitly granted:

```bash
cargo build --release --features gpu-vulkan --bin tetherscript
./target/release/tetherscript run --grant-gpu 0 examples/gpu_probe.tether
```

The `gpu` capability exposes device information, bounded Vulkan buffer
fill/readback, [numeric vector addition](docs/gpu-compute.md), and
`gpu.render_gltf` for depth-tested static glTF/GLB previews
with PNG output. It does not silently fall back to software. See
[native glTF rendering](docs/gltf.md) and [GPU access](docs/gpu.md). The existing
browser/WebGL renderer remains software-based. Native PNG/JPEG base-color
textures, samplers and mipmaps plus [core metallic-roughness PBR](docs/gltf-pbr.md)
are supported, including [MASK/BLEND transparency](docs/gltf-alpha.md) and
[bounded HDR environment lighting](docs/gltf-ibl.md); full PBR extensions, transmission, animation,
and CUDA remain separate work.

## What is not done yet

- Full runtime aliasing / XOR-mutability enforcement. Both backends now check
  explicit scoped `&`/`&mut` acquisitions, but escaped borrowed values, precise
  temporary/reborrow lifetimes, implicit reads/writes, and dynamic-alias moves
  remain open. See [runtime borrow limits](docs/runtime-borrows.md).
- TLS for PostgreSQL connections, binary-format row decoding, and
  `LISTEN`/`NOTIFY`. The native client pools connections, binds parameters through
  `Parse`/`Bind`, and supports transactions, but runs over a cleartext socket and
  decodes every value from text format.
- Remote package registries, dependency downloads, and lockfiles.
- Formatter.
- Connecting the existing Rust LSP completion, hover, and go-to-definition
  handlers to the stdio server, plus ownership diagnostics and exact spans.
  The VSCode client already provides completions, hovers, and navigation;
  other editors do not yet receive those features from `tetherscript lsp`.
- Complete Test262 and Web Platform Tests coverage. The JavaScript/browser
  runtime is an in-tree, zero-dependency compatibility track and currently
  implements a practical DOM/JS subset rather than every web standard.
- Full browser networking, navigation, DOM, CSS, rendering, JS, and Web API
  parity. The browser track is intended to become a native full-parity browser
  for agents, with conformance tracked explicitly rather than delegated to an
  external browser engine.
- Capability audit logs and richer resource budgets.
- Moving the remaining ambient host tools behind explicit capabilities. The
  `fs_*` and `process_*` builtins call the host directly and do **not** consult
  capability grants, so `fs_read` succeeds without `--grant-fs`. The capability
  objects do enforce — `fs` is undefined unless granted, and rejects absolute
  paths and `..` escapes — so prefer `fs.read(..)` over `fs_read(..)` when a
  script must be sandboxed. Sockets are no longer in this category: TCP and UDP
  require `--grant-tcp` / `--grant-udp` and are denied by default.
- Async scheduler.
- Tether IR lowering for control flow, closures, mutable slots, and all ownership
  operations.
- Optimization passes, machine IR, instruction selection, register allocation,
  native object emission, and debug information.
- Cross-compilation and stable C ABI interoperability.

## Repository layout

```text
src/
  ast.rs         — AST node definitions
  browser.rs     — experimental HTML/CSS parser, layout, and text renderer
  browser_js.rs  — dependency-free browser JavaScript DOM host bindings
  bytecode.rs    — bytecode instruction/chunk/function types
  capability.rs  — capability trait/object model
  compiler.rs    — AST to bytecode compiler
  http.rs        — HTTP built-in module surface
  http_client.rs — plain HTTP client helpers
  http_server.rs — dynamic handler HTTP server
  http_static/   — native cached static-file HTTP server
  interp.rs      — tree-walking interpreter
  ir/            — Tether IR model, lowering, verifier, and renderer
  json.rs        — in-tree JSON parser/encoder
  lexer.rs       — lexer
  lib.rs         — library surface for embedding
  lsp.rs         — LSP server
  output.rs      — output capture helpers
  parser.rs      — parser
  modules/       — file-relative import graph loading and namespace lowering
  package/       — local manifest discovery, validation, and scaffolding
  plugin.rs      — Rust host plugin API
  smtp.rs        — SMTP support
  system.rs      — filesystem/process/env/path/time/hash/base64/url tools
  token.rs       — token types
  value.rs       — runtime values, ownership slots, environments
  vm.rs          — bytecode VM
examples/
  hello.tether, fib.tether, closures.tether, ownership.tether, use_after_move.tether
editor/vscode/
  VSCode grammar and LSP client
docs/
  standard tools and CodeTether integration notes
```

## Roadmap

- [x] Lexer
- [x] Parser and AST
- [x] Tree-walking interpreter
- [x] Runtime ownership tracking
- [x] Bytecode compiler and VM
- [x] Initial straight-line Tether IR, verifier, and textual renderer
- [x] LSP server and VSCode extension, including module diagnostics,
  namespace completion, auto imports, and cross-file navigation
- [x] `Result` and `?` semantics
- [x] `for x in iterable` loops
- [x] JSON support
- [x] HTTP client/server support
- [x] Zero-default-dependency core build
- [x] Optional verified OpenSSL TLS client/server transport
- [x] Standard filesystem/process/env/path/time/hash/base64/url tools
- [x] Local packages and file-relative modules/imports
- [x] Experimental browser parser/layout/text renderer
- [x] Experimental dependency-free browser JavaScript host bindings
- [x] Native production debug report for bundled UI validation
- [x] Rust embedding/plugin host
- [x] Native PostgreSQL wire-protocol client (no driver dependency)
- [ ] Native full browser parity
- [ ] Full AST-to-Tether-IR lowering
- [ ] Optimization pass framework and machine IR
- [ ] First native backend and object-file emission
- [ ] Cross-compilation and stable C ABI interoperability
- [ ] Runtime `&mut` exclusivity enforcement
- [x] File-relative modules, explicit exports, and namespaced imports
- [x] Local package manifests, discovery, initialization, run, and check
- [ ] Remote dependency registry, lockfile, cache, add/update, and publish flows
- [ ] Native dependency-free template engine and Tera-compatible syntax
- [ ] Plugin and capability manifests as stable formats
- [ ] Audit stream for capability calls
- [ ] Formatter
- [ ] REPL
- [ ] Async scheduler