# Dependencies

| Upstream dependency | Rust replacement | Notes |
| --- | --- | --- |
| `bull` / `bullmq` | `bullmq-rs` | Rust BullMQ-compatible Redis queue crate. Re-exported from this crate for queue, worker, job, connection, and option types. |
| `@nestjs/common`, `@nestjs/core` | local structs/functions | Dynamic modules, providers, decorator metadata, and discovery hooks are represented as explicit Rust data structures. |
| `@nestjs/bull-shared` | local `bull_tokens`, `bull_messages`, `helpers`, `errors`, `utils::getQueueToken` | Upstream shared package is small enough to port directly in this crate. |
| `reflect-metadata` | `BullMetadataAccessor` maps | Runtime metadata is represented by explicit maps and metadata structs. |
| `tslib` | none | TypeScript helper runtime is not needed in Rust. |

`bullmq-rs` is preferred over writing a Redis queue from scratch because it already exposes `Queue`, `Worker`, `Job`, `RedisConnection`, job options, worker options, and backoff/state types matching BullMQ concepts.
