# Terminal coding workbench

The workbench is written in tetherscript, under `examples/coding_tui/`, with
`examples/coding_tui.tether` as its entry point. It stays **terminal-only**:
no native window, browser, external editor, or remote rendering service.

## Default `kv` startup

From this checkout, start with:

```bash
kv                 # from any project directory; opens the agent chat
kv --providers     # redacted list of discovered providers, no TUI
```

`kv` is installed as `~/.local/bin/kv`, a symlink to this checkout's `kv`, so it
always runs the current source. The current directory is the agent's project root.

Providers are discovered the same way as CodeTether's `ProviderRegistry::from_vault`:
list `VAULT_MOUNT` (default `secret`) / `VAULT_SECRETS_PATH` (default
`codetether/providers`), then read every entry. KV v1 and v2 responses are accepted.
Each record keeps all of its fields (`api_key`, `base_url`, `organization`,
`headers`, and provider-specific extras). For `openai-codex`, `codex` and
`chatgpt`, an `api_key` takes precedence; otherwise `access_token`,
`refresh_token` and `expires_at` are required (OAuth). Unreadable, invalid,
nested or unsafe-named entries are skipped and reported by name only.
`KV_PROVIDER_PATH` optionally restricts loading to one entry.

Selection follows `TETHERSCRIPT_PROVIDER`, `TETHERSCRIPT_AGENT_PROVIDER`, then the
provider part of `CODETETHER_DEFAULT_MODEL`; a requested provider that did not load
stops startup instead of silently switching. In the TUI, `l` or `:providers`
lists entries and `:provider NAME` selects one. To use the command name `kv` from other
directories, put this checkout on `PATH` (or symlink its `kv` into a PATH directory).
The launcher resolves its own location; the current directory is the project root.

Startup runs this **exact argument sequence** by default:

```bash
vault token create     -role=dev-role     -entity-alias=dd997fa5-a226-c7c7-c584-09896a1936cf     -policy=default     -policy=codetether     -policy=codetether-providers
```

`VAULT_FORMAT=json` requests machine-readable output without changing those
arguments. Existing Vault authentication and `VAULT_ADDR` must already be
configured. The minted token is used for `vault kv list` / `vault kv get` and,
after an OAuth refresh, `vault kv patch` of the rotated Codex credentials (the
`codetether-providers` policy grants update on the provider entries). No loaded
provider is an error. Vault lease renewal is not ported.

Neither token, API key, nor base URL is printed or written to a credential file.
The token and selected configuration are handed to the process in environment
variables. They remain accessible to the same OS user/privileged processes;
this is not a secret-isolation sandbox. Token creation/read failures stop
startup with sanitized diagnostics, not raw Vault output. Tokens follow the
Vault role's TTL; the launcher does not renew or revoke them at exit. Helper
scripts in `scripts/kv/` use private stdout pipes; do not run them directly.

## Agent chat (default view)

With a provider loaded, `./kv` opens the **agent chat**. Type a request and press
Enter. Requests are built like codetether-agent's `openai_codex` provider:

- `POST {base}/responses` with `model`, `instructions`, `input`,
  `include: ["reasoning.encrypted_content"]`, `prompt_cache_key`
  (`codetether:` + first 16 bytes of SHA-256(instructions)), `stream: true`,
  `store: false`, `tool_choice: "auto"`, `parallel_tool_calls: true`, `tools`.
- Model strings like `gpt-6-astra-fast:high` resolve to model, `reasoning`
  (`effort`, `summary: "auto"`) and `service_tier` (`priority`/`ultrafast`) with
  the same alias rules; `ultra` is sent as `max`.
- OAuth entries go to `https://chatgpt.com/backend-api/codex/responses` with
  `Authorization: Bearer`, `chatgpt-account-id` (stored, or decoded from the
  id/access JWT) and `version: 0.159.1`; API-key entries use `base_url` (default
  `https://api.openai.com/v1`). `x-codex-turn-state` is captured from the first
  response of a turn and sent on later rounds of that turn.
- History replays reasoning items, assistant text, `function_call` and paired
  `function_call_output` items; an empty input gets the same continuation anchor.
- Error text for 401 scope/account problems and `retry-after` annotation match.

The default model is the `CODETETHER_DEFAULT_MODEL` model when its provider
matches the selected one, otherwise `gpt-5.5`; `/model NAME` changes it. Reasoning
effort honors `CODETETHER_OPENAI_CODEX_THINKING_LEVEL` /
`..._REASONING_EFFORT`.

Agent tools use codetether-agent's names and schemas: `read` (offset/limit) and
`list` run automatically through the `fs` grant. `write`, `edit` (exact match;
`replace_all` for multiple occurrences) and `bash` (`sh -c` in the project root or
`cwd`, `timeout` seconds up to 300, Vault variables removed) show
**Approve: ... (y/n)** and run only after `y`; `n` tells the model the action was
denied. A turn stops after 25 model rounds. The system prompt is codetether's
`build_base.md` (embedded verbatim, regenerated by `agent/gen_build_prompt.tether`)
with `{cwd}` filled in, the project-root `AGENTS.override.md`/`AGENTS.md`, and the
GitHub-auth, worktree and build-mode guardrail suffixes. Parent-directory
AGENTS files are outside the `fs` grant and are not read.

OAuth refresh matches the reference: before each request a token within 300s of
expiry is refreshed, and a 401 forces one refresh and a single retry. Refresh
posts the `refresh_token` grant (same client ID) to
`https://auth.openai.com/oauth/token`, keeps the old refresh token when none is
returned, then re-reads Vault: if another process already rotated the token it
adopts that, otherwise it patches `access_token`, `refresh_token`, `expires_at`
and `id_token` back (JSON on stdin, never in argv). A failed Vault write keeps
the new token for the session.

**Not ported:** WebSocket transport and pooling, streamed token-by-token display
(the reply appears when the response completes), the host-wide refresh lock,
live `/models` discovery and stream recovery. Requests block the UI while running.

### Measured parity (live, same prompt and project)

`artifacts/parity-live.F375XG` runs `codetether run` and `kv` side by side. Both
send `chatgpt-codex-responses-http` requests to the same backend with the same
model resolution (`gpt-6-astra-fast:high` → `gpt-6-astra`, effort `high`,
summary `auto`, tier `priority`), call `read` and answer `alpha`. Remaining
differences: codetether's instructions are ~42.6 KB (it adds global AGENTS
files plus its runtime context and full tool catalog) versus ~4.6 KB here
(`build_base.md` verbatim, project `AGENTS.md`, and the same three guidance
suffixes); here only `read`, `write`, `edit`, `list` and `bash` are offered; and
codetether makes an extra title-generation request. Set `KV_TRACE_REQUESTS=path`
to record a non-secret per-request summary (header names, not values).

Launcher settings:

| Setting | Default | Purpose |
| --- | --- | --- |
| `VAULT_MOUNT` / `VAULT_SECRETS_PATH` | `secret` / `codetether/providers` | Provider prefix |
| `KV_PROVIDER_PATH` | unset (discover all) | Restrict loading to one Vault entry |
| `TETHERSCRIPT_PROVIDER` | unset | Preferred provider name or backend |
| `KV_PROJECT_ROOT` | current directory | Scope for project filesystem access |
| `KV_GPU` | `off` | Set an adapter index (e.g. `0`) to enable model previews |

`./kv --plain` retains printed frames in scrollback. `./kv --help` needs no Vault
access. The launcher targets Linux/POSIX tools: Bash, `readlink -f`, `env -u`, Vault,
and the canonical installed `tetherscript` with `gpu-vulkan` support. Follow the
repository build policy unless the maintainer explicitly overrides it.

## Direct launch without Vault

```bash
# GPU + terminal UI, no provider configuration needed:
tetherscript run --grant-fs . --grant-gpu 0 examples/coding_tui.tether

# Deliberately disable GPU features:
tetherscript run --grant-fs . examples/coding_tui.tether -- --no-gpu
```

GPU previews are enabled by default; the extra script-side `--gpu` is no longer
needed (it remains accepted for compatibility). The runtime still requires the
explicit `--grant-gpu` grant. Missing grants, drivers or adapters stop startup with
an error; the app never silently switches to editor-only mode. Use `--no-gpu`
explicitly for that mode; `--gpu` and `--no-gpu` together are rejected. `--plain`
only changes terminal presentation. The GPU renders **asset previews**; it does
not accelerate text editing or open a native window.
Use an ANSI truecolor terminal with a Unicode half-block glyph (`▀`). Set
`COLUMNS` and `LINES` to the desired dimensions; the runtime's size API reads
these environment variables rather than live terminal resize events.

## Editing workflow

Startup now shows a welcome menu. **Choose a letter and press Enter**:

- `b`: browse numbered files/folders; type a number to open/enter it.
  `..` goes to the parent; `a` toggles hidden files (hidden by default).
- `o` / `n`: open / new file, with a path prompt.
- `e` / `i` / `d`: edit / insert / delete, with a line-number prompt.
  Editing/inserting then asks for the entire new line, preserving spaces.
- `s` / `u`: save / undo. `f` searches and `g` goes to a line.
- `c` checks; `r` asks before running trusted saved code.
- `p` prompts for a GPU model path; `v` returns to the editor; `t` shows output.
- `h` returns home, `?` opens help, `<` / `>` scroll the current pane.
- `q` quits. With unsaved changes, choose **save / discard / cancel**.

At any prompt, `/cancel` goes back without changing the buffer. The current API
uses cooked, line-oriented input, not a Vim-style cursor editor. Actions require
Enter. Instructions and errors wrap into readable rows instead of a clipped footer.

Paths and replacement text are literal: do not add shell quoting around spaces.
Paths are always relative to the granted project root, **not** the displayed folder.

```text
o
examples/hello.tether
e
9
    greet("terminal workbench")
u
c
r
no
p
examples/gltf_pbr_scene.glb
v
q
```

Each row is one Enter-confirmed response. This example undoes its edit, checks
the original, cancels execution, previews the model, and never writes a file.
The original colon commands remain available for scripting and experienced users:

| Command | Effect |
| --- | --- |
| `:ls [DIR]` | Show a sorted directory listing; defaults to project root |
| `:open PATH` / `:new PATH` | Open UTF-8 text / prepare a new buffer |
| `:replace N TEXT` | Replace the numbered line; omitted text makes it empty |
| `:insert N TEXT` | Insert before N; line-count + 1 appends |
| `:delete N` | Delete a line |
| `:undo` / `:clear-undo` | Undo one edit / explicitly forget history (100-edit cap) |
| `:save` | Write only if the original disk snapshot still matches |
| `:discard` | Explicitly discard the buffer without writing |
| `:goto N` / `:find TEXT` | Jump to a line / first literal match |
| `:next` / `:prev` | Scroll the active pane by ten rows |
| `:editor` / `:output` | Switch to source / captured command output |
| `:check` | Check the saved `.tether` file |
| `:run!` | Explicitly execute trusted saved `.tether` code |
| `:preview PATH` | Render self-contained glTF/GLB using Vulkan |
| `:help` | Command reference (use `:next` to read more) |
| `:quit` / `:quit!` | Safe quit / explicitly discard unsaved changes and quit |

One buffer is open at a time. Unsaved buffers block open/new, normal quit, and
check/run. Edits preserve untouched Unicode, spaces, CRLF, and trailing-newline
state. A trailing newline is represented by a final empty line. Text buffers
are limited to 256 KiB after reading; this is not a bounded filesystem read.
Undo stores up to 100 full text snapshots.

## Safety boundaries

- All project I/O uses the scoped `fs` capability, including previews. Absolute
  paths, upward traversal, and escaping existing symlinks are rejected by it.
- Saving compares current disk content against the last open/save snapshot;
  new files refuse an already-existing target. This is **not an atomic save or
  compare-and-swap**: concurrent changes between check and write, interrupted
  writes, and the underlying capability's TOCTOU limits remain possible.
- Check/run refuses dirty buffers and detects disk drift, uses argv (no shell),
  captures stdout/stderr, and requests a 10-second process timeout. No grants
  are forwarded. The minted `VAULT_TOKEN` and `KV_PROVIDER_CONFIG` are removed
  from the subprocess environment. The executable is the installed
  `tetherscript` resolved from `PATH`; use a trusted PATH.
- **Only run trusted code.** The runtime's existing ambient `fs_*`/`process_*`
  gap means missing grants are not an OS sandbox. Other inherited credentials,
  files, and child processes can still be reached by code you execute. Timeout
  handling kills the direct child, not an entire descendant process group;
  descendants holding stdout pipes can delay return.
- File names, source, diagnostics, and child output have C0/C1 terminal controls
  stripped for display. Source on disk/in memory is not rewritten by sanitizing.
  Only trusted preview rows emit truecolor ANSI escapes.
- Normal quit and EOF restore the alternate screen. EOF with a dirty buffer
  prints a JSON-encoded recovery copy without saving it. A process kill/runtime
  panic may bypass cleanup; use `printf '\033[0m\033[?25h\033[?1049l'` to restore
  the terminal. `--plain` avoids alternate-screen state.

GPU preview dimensions are capped at 100×60 pixels and adapted to terminal size.
Vulkan performs the rasterization; tetherscript converts RGBA readback into
foreground/background half-block cells. Preview does not save PNGs or mutate
source buffers. External glTF buffers/textures are not implicitly fetched:
use self-contained assets. Unsupported assets return the GPU API's error.

## Reproducible tests

```bash
bash scripts/test-coding-tui.sh
TEST_GPU=1 bash scripts/test-coding-tui.sh
```

Tests run the installed binary and do not invoke Rust compilation themselves.
They retain all logs and scratch data under `artifacts/coding-tui-tests.*`.
Pure tetherscript unit tests cover edits, immutable state transitions, Unicode,
CRLF, command guards, sanitization, and pixel packing. Real filesystem/subprocess
checks exercise conflict handling and credential stripping on both backends.
Scripted stdin sessions exercise startup/exit plus guided navigation, editing,
save/run confirmations and EOF recovery. They are not raw-key or screenshot tests.
A separate interactive PTY smoke run is retained at
`artifacts/coding-tui/usability-terminal.log` (static/local, exit 0).

Vault tests are **mocked local**: a fake `vault` verifies the exact token argv,
token-to-KV handoff, v1/v2 value loading, fail-closed startup, and absence of fixture
credentials in logs. They do not establish live Vault/provider access. The opt-in
GPU run is **static/local real-hardware execution**, not a mocked GPU test.