# nestrs-bull

Rust port of `@nestjs/bull` 11.0.4 from `bull-upstream/packages/bull`.

The TypeScript upstream wraps the legacy Node `bull` package. This Rust port keeps the `@nestjs/bull` file and API naming surface where practical, while using the Rust `bullmq-rs` crate as the queue backend/re-export because it is the available Rust BullMQ-compatible Redis queue implementation.

See `PORT_MAP.md` for the upstream-to-Rust file map and `DEPENDENCIES.md` for replacement notes.
