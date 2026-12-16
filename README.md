# nestrs-bull

Rust port of `@nestjs/bull` 11.0.4 from `bull-upstream/packages/bull`.

The TypeScript upstream wraps the legacy Node `bull` package. This Rust port keeps the `@nestjs/bull` file and API naming surface where practical, while using the Rust `bullmq-rs` crate as the queue backend/re-export because it is the available Rust BullMQ-compatible Redis queue implementation.

See `PORT_MAP.md` for the upstream-to-Rust file map and `DEPENDENCIES.md` for replacement notes.

## Native Nest application and BullMQ

The `bull::native` API is separate from the legacy `BullModule` metadata API.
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
connection is released. A producer retained outside the app rejects operations
after close. Abort/forced-process-termination behavior is not part of this
contract.

This path uses `bullmq-rs` 2.3.0 and BullMQ Redis scripts. Do not mix this path
with old Rust Bull 1.1 Redis keys in the same queue prefix. The native handler
reports success/failure but does not return a JSON result. Backend job options
include attempts, backoff and deduplication; their exact NestJS/BullMQ parity
is not covered by this slice. Default/per-job `removeOnComplete` and
`removeOnFail` retention from the JS API are **not available** in this backend
and should not be treated as equivalent. There is no automatic `@Processor`
discovery, dynamic worker concurrency, queue event mapping, or full migration
of existing queue data.

The real fixture only accepts a plain IPv4 loopback address. Start a disposable
Redis process on a dedicated loopback port with persistence disabled and run:

```sh
NESTRS_BULL_FIXTURE_URL=redis://127.0.0.1:16389 \
  cargo test --locked --test native_bullmq -- --ignored
```

Do not point the fixture at application data; it generates a unique queue prefix
on each run.

For the optional bidirectional test, install Node `bullmq@5.77.2` into a
temporary directory with npm scripts disabled and set `NODE_PATH` to its
`node_modules`. Use the same disposable Redis endpoint and fresh
`NESTRS_BULL_WIRE_FIXTURE_PREFIX=nest-bull-wire-fixture-<unique-id>` in both
processes. With the Rust test binary already compiled, first start
`node tests/fixtures/interop.cjs`, then run
`cargo test --locked --test native_bullmq exchanges_native -- --ignored`.
