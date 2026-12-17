# nestrs-bull

Rust port of `@nestjs/bull` 11.0.4 from `bull-upstream/packages/bull`.

The TypeScript upstream wraps the legacy Node `bull` package. This Rust port keeps the `@nestjs/bull` file and API naming surface where practical, and keeps the original Rust `bullmq-rs` 1.1 metadata/re-export API available. The native runtime below uses the first-party BullMQ client.

See `PORT_MAP.md` for the upstream-to-Rust file map and `DEPENDENCIES.md` for replacement notes.

## Native Nest application and BullMQ

Enable the opt-in feature in applications that need the first-party backend:

```toml
nestrs-bull = { version = "0.1.4", features = ["native-bullmq"] }
```

The `bull::native` API is separate from the legacy `BullModule` metadata API.
The native feature requires Nest Core 0.2.4.
Default consumers do not acquire the first-party backend or Nest Core via
this crate. Feature-enabled consumers retain the legacy API, so Cargo builds
both backend families when the feature is enabled.
Use `BullMqModule::forRootAsync` with Nest Core `AsyncModuleOptions<BullSettings>`
to inject the application's Redis settings; `BullSettings::new` accepts a Redis
URL. Register a named queue with `BullMqModule::registerQueue("media")` in a
producer module. A Nest injectable constructor can request
`#[Inject(token = getQueueToken("media"))] queue: Arc<NamedQueue>`.
Producers use `queue.add(name, json_payload, job_options).await`.

Implement `WorkerHost::process` on a singleton Nest provider and export it from
its owner module. Add
`BullMqModule::registerWorker::<MediaWorker>("media", Workers::definition())`
to start processing during application bootstrap. Each worker registration has
concurrency 1, and application shutdown waits for active jobs before the queue
connection is released, with a 30-second worker drain budget. A producer retained outside the app rejects operations
after close. Abort/forced-process-termination behavior is not part of this
contract.

The native path uses taskforcesh's published `bullmq-official` 1.5.0. Later
1.5.1–1.5.4 releases pin yanked Serde 1.0.229 exactly and are not used.
Do not mix this path with old Rust Bull 1.1 Redis keys in the same queue
prefix. The native handler reports success/failure but does not return a JSON
result. A failure stores a generic processor error rather than leaking the
host error (which may contain private data) into Redis. There is no automatic
processor discovery, dynamic concurrency, event
mapping, or migration of existing queue data.

Register queue defaults with `BullMqModule::registerQueueWithOptions`:

```rust,ignore
use bull::native::{BullMqModule, JobOptions, KeepJobs, RemoveOnFinish};

let media = BullMqModule::registerQueueWithOptions("media", JobOptions {
    remove_on_complete: Some(RemoveOnFinish::Bool(true)),
    remove_on_fail: Some(RemoveOnFinish::Options(KeepJobs {
        age: Some(86_400), // seconds
        count: Some(10),
        limit: None,
    })),
    ..Default::default()
});
```

Per-job options can override these defaults. Retention is applied when jobs
finish, not by an independent expiry scheduler. Avoid logging Redis
connection credentials or sensitive job arguments.

The real fixture only accepts a plain IPv4 loopback address. Start a disposable
Redis process on a dedicated loopback port with persistence disabled and run:

```sh
NESTRS_BULL_FIXTURE_URL=redis://127.0.0.1:16389 \
  cargo test --locked --features native-bullmq --test native_bullmq drains_redis_worker -- --ignored
NESTRS_BULL_FIXTURE_URL=redis://127.0.0.1:16389 \
  cargo test --locked --features native-bullmq --test native_bullmq official_backend_enforces -- --ignored
```

Do not point the fixture at application data; it generates a unique queue prefix
on each run.

For the optional bidirectional test, install Node `bullmq@5.77.2` into a
temporary directory with npm scripts disabled and set `NODE_PATH` to its
`node_modules`. Use the same disposable Redis endpoint and fresh
`NESTRS_BULL_WIRE_FIXTURE_PREFIX=nest-bull-wire-fixture-<unique-id>` in both
processes. With the Rust test binary already compiled, first start
`node tests/fixtures/interop.cjs`, then run
`cargo test --locked --features native-bullmq --test native_bullmq exchanges_native -- --ignored`.
