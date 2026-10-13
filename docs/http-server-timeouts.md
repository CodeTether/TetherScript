# Native HTTP/HTTPS request timing

Starting with local source version `0.1.0-alpha.32`, the dynamic native HTTP and
HTTPS servers separate request I/O from idle keep-alive waiting.

## Policy

- The first request receives a five-second socket read timeout.
- After a response, a reused connection with no buffered bytes gets a two-
  millisecond idle wait. An idle timeout or EOF closes that connection normally.
- Once a reused request has begun, its remaining start line, headers and body
  again use the five-second request I/O timeout.
- Already-buffered pipelined requests do not enter the idle wait.
- Timeouts while reading an active request retain their parser-stage diagnostic
  and produce the existing closing parse-error response, rather than an empty reply.

These are per-I/O timeouts, not an absolute whole-request deadline. This does not
add concurrent handler execution, a TLS-handshake deadline, rate limiting, or
production slow-client protection. Put the appropriate edge controls in front of
public deployments. The native accept/handler loop remains synchronous.

## Implementation

`http_server_connection_request.rs` owns timing and request acquisition. The
connection loop receives a typed timeout setter from either the TCP listener or
the OpenSSL listener, so both transports follow the same policy. Error response
serialization is kept separately in `http_server_connection_errors.rs`.

Previously, the listener set a two-millisecond timeout before the first HTTP
request. The line reader converted timeout errors to an empty request, silently
closing clients that sent valid requests after normal scheduling/TLS delays.

## Observed development evidence

On the real Spotless Lights HTTPS application, using its actual assets and trusted
local certificate, the installed alpha.32 runtime returned HTTP 200 after
post-handshake delays of 0, 50, 250 and 500 ms. A first request fragmented by
100 ms and a reused connection fragmented by 100 ms also returned HTTP 200.
All 47 actual application JS modules loaded under four-way concurrent requests.
An expired partial request returned HTTP 400 with its timeout diagnostic; idle
keep-alive still closed promptly. These are static/local runtime observations,
not a production deployment or a throughput claim.

The installation retained `gpu-vulkan,openssl-tls,tera`; native GPU metadata
reported the real RTX 2080 SUPER with backend `vulkan` and `hardware: true`.
No model/roofline inference capability is implied by this transport repair.

Read real GPU metadata after granting the device explicitly:

```bash
tetherscript run --grant-gpu 0 examples/gpu_device_info.tether
```
