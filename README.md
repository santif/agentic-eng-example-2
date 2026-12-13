# Ronda

Ronda helps people find workshops, book seats and join a waitlist. When a confirmed participant cancels, the first person still waiting gets the seat.

Read the [knowledge base](kb/index.md), [OpenAPI contract](contracts/openapi.json) and [UI guide](kit/ui/README.md).

## Run locally

Use Linux, Bash, Docker Compose, curl, OpenSSL, Rust 1.100.1 with rustfmt and the wasm32-unknown-unknown target, and wasm-bindgen-cli 0.2.130. The browser tests also need Chromium. Run these commands from the repository root.

```sh
cargo build --locked
scripts/web.sh
scripts/up.sh
scripts/run.sh
```

The private Compose project binds PostgreSQL, Redis, NATS and Keycloak to loopback ports 16432, 16379, 14222 and 18081. The foreground script starts the BFF at [Ronda](http://127.0.0.1:18080), the gateway on 18082, Scheduling on 18083 and Enrollment on 18084. The BFF serves the WASM build and holds credentials in Redis. Change the display time zone with the TIME_ZONE environment variable.

The local realm creates participant accounts `ana` and `bruno`. The account `clara` can also organize workshops. The generated test password lives in the ignored local environment file. The password grant is enabled for automated integration tests in this development realm only. Keep environment variables and authentication responses out of logs.

Stop the Rust processes with Ctrl+C. Run `source scripts/env.sh` followed by `docker compose down` to stop the local infrastructure. Named volumes persist.

## Verify

```sh
cargo test --locked
cargo tree -p enrollment -p scheduling
cargo run --locked --bin export_contracts
git diff --exit-code -- contracts
```

The two domains take an explicit decision time and have no dependencies. The operation registry in `crates/contracts` generates OpenAPI and the MCP tools. Times use Unix seconds. Scheduling writes an outbox event in the same transaction as publication. Enrollment projects that event from JetStream and locks each workshop row before deciding a write.

With all processes running, set PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH to the Chromium executable if needed. In a second terminal run

```sh
source scripts/env.sh
cargo test --locked -p gateway --test channels --test browser -- --ignored
cargo test --locked -p redis-kit -p jetstream-kit -- --ignored
```

These tests use Keycloak, PostgreSQL, Redis and JetStream. Each run creates new workshops. Coverage includes OIDC, CSRF, logout, audience checks, read-only MCP access, enrollment retries, promotion and competing REST and MCP requests for the last seat.

For the isolated UI build, follow the [UI prerequisites](kit/ui/README.md) and run `scripts/extract-ui.sh`.

### Independent checks and CI

With the services running, start from a clean Git checkout and run `scripts/check.sh`. It needs Clippy, rustfmt and the browser prerequisite above. It runs the deterministic suites in order and writes the Git revision, input digest, commands and outcomes to a local verification receipt. The checks use new identifiers so they can share the persistent development database.

- `scripts/check-domains.sh` builds each domain on its own, offline. Cargo checks the dependency tree and Clippy rejects direct use of clocks.
- `scripts/extract-kits.sh` copies each infrastructure library and its own lockfile into a fresh directory. The isolated processes receive the connection settings for their respective service and run neutral tests against Redis and JetStream.
- `STORYBOOK_OUTPUT="$PWD/.local/catalog" scripts/extract-ui.sh` builds and tests the UI from the current commit and retains the static files.

The [CI workflow](.github/workflows/verify.yml) starts a fresh stack and retains the receipt and catalog separately. No external model or editorial approval is part of that workflow. Keep exploratory notes separate and remove credentials, personal data and session information from any shared report.

### Recover publication delivery

Scheduling reports the age of the oldest pending outbox record in seconds, including during a broker outage. Enrollment reports pending deliveries and redeliveries. Pool and connection failures, deadlocks, serialization failures and lock timeouts retry with increasing delays. Invalid events, permanent data errors and failed constraints go to the durable subject `quarantine.published.v1`. The broker must confirm the quarantine write before the original delivery is acknowledged.

Review the reason and original identifier on the next quarantined event. After correcting its cause, validate the corrected payload against the [event schema](contracts/WorkshopPublished.v1.schema.json). Keep the event identifier. From a shell with `scripts/env.sh` sourced, run `cargo run --locked -p services -- replay "$CORRECTED_EVENT_FILE"`. The command handles one event. A mismatched identifier, invalid payload or duplicate publication within the five-second broker window leaves the quarantined item available for redelivery. Verify the resulting workshop through a fresh detail query.

### Knowledge and contract changes

Start from the [coverage table](kb/index.md#coverage). The [operation registry](crates/contracts/src/lib.rs) supplies the route, role, scope, typed request and reply. The [MCP catalog](contracts/mcp.json) uses the operation ID as the tool name. The checker compares the schemas after resolving local references. A live client also checks each advertised tool against the exported catalog.

Run `cargo run --locked --bin export_contracts` and `cargo run --locked -p knowledge -- --write` after changing a relationship. Review the generated diff and run `cargo test --locked -p knowledge`. The negative tests alter the actual bundle in memory to exercise rejection paths.

The gateway reads `SCHEDULING_URL` and `ENROLLMENT_URL` for its internal destinations. Defaults are the loopback URLs shown above. Configure only trusted service endpoints. The SPA release build runs under a content security policy that pins its bootstrap script. Rebuild and restart the BFF when that script changes.

The browser journey uses the agent's loopback redirect on port 18085 and discovers Keycloak from the protected resource. It starts with a read grant and requests enrollment separately. Each tool advertises one output schema covering its successful result and operation-specific rejections. The dedicated expiry check waits for a real token to expire (about five minutes in the local realm). The manual clock and reset exist only inside the test adapter. There are no public control routes.

### Local outage tests

Use `scripts/faults.sh` only when the Ronda stack is dedicated to testing. It stops and restarts Redis and NATS in the local `ronda-workshops` project, one at a time. It checks both databases for premature writes, compares the browser's intent before and after recovery, and follows a pending publication through the outbox and inbox. Run it separately from other live tests. CI includes it by setting `RONDA_FAULT_TESTS=1` when running `scripts/check.sh`. The isolated quota test uses a fresh Redis prefix and an ephemeral loopback listener.

The [participant client](crates/participant-client/src/lib.rs) builds a plain-text confirmation with the workshop name, start in UTC and the effect of the proposed change. Render that text literally, obtain an explicit decision and request the matching grant. A refusal produces no request. Reuse the confirmed action when retrying. Only a full-workshop rejection can produce a waitlist offer and the participant must decide again. The [browser journey](apps/gateway/tests/browser.rs) exercises both questions and both OAuth grants.
