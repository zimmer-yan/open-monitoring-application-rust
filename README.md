# Open Monitoring Application (OMA)

`oma` is a small Rust monitoring daemon to keep an eye on a few basic checks:

- DNS lookup checks (does this hostname resolve to the expected IP + record type?)
- HTTP status code checks (does this URL return the code I expect?)

It reads monitor definitions from `oma.yaml`, runs in a loop, and sends a webhook when a monitor fails enough times in a row.

This is intentionally lightweight and still evolving, but it is already usable for simple self-hosted monitoring.

This is also my first rust project, as such the code might be suboptimal, any input is welcome.


## Requirements

- Rust toolchain (stable)
- `cargo`

If you do not have Rust installed yet:

```bash
curl https://sh.rustup.rs -sSf | sh
```

## Run

From project root:

```bash
cargo run
```

The app looks for `oma.yaml` in the working directory.

## Config format (`oma.yaml`)

Take a look at the `oma-example.yaml`

Or here:

```yaml
monitors:
  foo:
    type: dnslookup
    url: example.com
    record_type: A
    resolved_ip: 127.0.0.1
    run_interval: 30
    signal_after_subsequent_fails: 1
    failure_webhook: http://localhost:9999/webhook

  bar:
    type: httpstatuscode
    url: http://google.com
    httpstatuscode: 200
    run_interval: 10
    signal_after_subsequent_fails: 2
    failure_webhook: http://localhost:9999/webhook
```

### Fields

Common monitor fields:

- `run_interval`: seconds between runs for this monitor
- `signal_after_subsequent_fails`: send webhook after N consecutive failures (default: `1`)
- `failure_webhook`: webhook URL to receive failure events

`dnslookup` fields:

- `url`: hostname (for example `example.com`)
- `record_type`: currently checks `A` or `AAAA` from the resolver result
- `resolved_ip`: expected IP address

`httpstatuscode` fields:

- `url`: full URL (for example `https://example.com/health`)
- `httpstatuscode`: expected HTTP status code (for example `200`)

## Webhook payload

On signal, `oma` posts JSON like:

```json
{
  "monitor_name": "foo",
  "error_message": "DNS lookup for `foo` returned ...",
  "consecutive_failures": 3
}
```

## Developer commands

Format all Rust files:

```bash
cargo fmt
```

Run clippy:

```bash
cargo clippy
```

Strict clippy (treat warnings as errors):

```bash
cargo clippy -- -D warnings
```

Compile check:

```bash
cargo check
```
