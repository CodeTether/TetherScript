# Native page scripts and optional resource failures

The native browser executes an in-tree JavaScript subset. A failed resource
request is not, by itself, evidence that it cannot execute page JavaScript.

`BrowserPage::run_scripts()` prepares external resources before running scripts.
Stylesheets (including font CSS), images, preload hints, and source maps are
optional for this startup operation. An unavailable optional resource produces
a `PageEventKind::Network` event with action `resource.error`, naming its kind,
URL, resolved URL, and failure reason. Other scripts can still execute.

The asset is **not** registered as successfully loaded. Existing route/network
records remain available, and `validate_external_resources()` still reports
missing document resources. Missing or denied executable scripts and required
module imports remain errors. JavaScript execution errors remain errors too.

## What the CORS message means

`CORS blocked cross-origin request from … to …` is produced when the native
origin policy denies the outgoing request, before contacting the target. It is
not proof that the remote server rejected a request. The separate message
`CORS blocked external resource from … to …` reports a response-header check.

This change does not disable either check or automatically allow a third-party
origin. `allow_origin()` explicitly permits an origin; response CORS checks still
apply. Resource registries and routes do not imply ambient network fetching.

## Reproduce locally without fetching a website

```bash
cargo run --example browser_optional_resources
cargo test --test browser_optional_resources
```

The example registers an application script and references a denied font
stylesheet. It asserts that the script changes the DOM, prints the non-fatal
resource diagnostic, and checks that resource validation still reports the
unavailable stylesheet. These are fixture-backed native tests, not live-site
or complete web-platform conformance evidence.

Tool adapters should report resource failures separately from JavaScript
execution status. The `hint`, `scripts_executed`, and `script_error` wrapper
fields sometimes shown by callers are not emitted by this repository's native
host; those adapters must derive their status from actual execution outcomes.