# Multi-file plugins without application rebuilds

`PluginHost::load_file` links an entry script and its transitive file-relative
imports. Imported exports stay namespaced. The normal module rules apply:
cycles, missing/duplicate exports, invalid paths and package-root escapes are
errors. The linked file program also runs through static ownership analysis.

```rust,no_run
use tetherscript::plugin::PluginHost;
let host = PluginHost::new();
let mut plugin = host.load_file("examples/plugin_modules/controller.tether")?;
let quote = plugin.call("quote", &[])?;
# Ok::<(), tetherscript::plugin::PluginError>(())
```

The example imports `pricing.tether` and returns 21. Change its unit price from
7 to 8 and load the file again to get 24. A previously loaded `LoadedPlugin`
retains its existing state; `PluginHost` itself does not watch files.

`load_source` remains a source-string API, with no implicit filesystem access.
Imports there now return a diagnostic directing the caller to `load_file`.
Existing grants, capability auditing, initialization/hook step budgets, and
bounded stdout capture remain active for imported code too. File graph loading
is host-authorized access, not a script filesystem grant.

## Actix development loop

`ActixPlugin::from_file(...).hot_reload(true)` checks the entry and dependencies
before requests. It compares source contents and resolved import edges, not
timestamps: nested helpers, same-size/same-timestamp edits, newly added imports
and symlink target changes are considered. Disabling reload freezes the whole
graph captured at startup, not only the entry source.

Changes are parsed, linked, ownership-checked, initialized in a sandbox and
checked for the requested hook before activation. A failure keeps the previous
generation and is exposed through `ActixPlugin::reload_error()`. Restoring the
original source clears that diagnostic even if no generation change is needed.
Hook execution errors after successful initialization are normal request errors;
reload validation does not prove all business logic correct.

Each worker initializes from the accepted in-memory source graph. It never
reopens helper files while creating that generation's interpreter. In-flight
requests may finish on the previous generation; a worker's runtime state resets
when it next observes a new generation. Host grants are still worker-local.

Use the Forgejo-built `actix_module_server` example application with the entry
file as its optional first argument. GET `http://127.0.0.1:18081/quote`, then edit
the helper: the next valid generation returns `total: 24`, without a Rust rebuild
or server restart. A malformed helper retains the last working response.

## Limits

Development reload reads and parses the dependency graph per request; disable it
for immutable production deployments. Multiple filesystem writes are not an
atomic deployment transaction. Validation executes top-level initializers, as
before: keep them free of external side effects. Step budgets limit execution,
not graph parsing or total memory, and this API adds no new OS sandbox guarantee.