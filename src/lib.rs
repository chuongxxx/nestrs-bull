//! Rust port of `@nestjs/bull`.
//!
//! Source baseline: `bull-upstream/packages/bull` package `@nestjs/bull` 11.0.4.
//! Queue backend: `bullmq-rs` 1.1.x, a Rust BullMQ-compatible Redis queue.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

extern crate self as bull;

pub mod bull_constants;
pub mod bull_explorer;
pub mod bull_messages;
pub mod bull_metadata_accessor;
pub mod bull_module;
pub mod bull_providers;
pub mod bull_tokens;
pub mod bull_types;
pub mod decorators;
pub mod enums;
pub mod errors;
pub mod helpers;
pub mod interfaces;
pub mod utils;

pub use bull_explorer::{BullExplorer, BullExplorerError, BullExplorerEventHandler};
pub use bull_macros::QueueProcessor;
pub use bull_messages::NO_QUEUE_FOUND;
pub use bull_metadata_accessor::BullMetadataAccessor;
pub use bull_module::{BullModule, DynamicModule, ModuleImport, Provider};
pub use bull_providers::{
    BullQueue, BullQueueProcessorRegistration, createQueueOptionProviders, createQueueProviders,
};
pub use bull_tokens::JOB_REF;
pub use bull_types::{
    BullQueueEvent, BullQueueEventOptions, BullQueueProcessor, BullQueueProcessorCallback,
    BullQueueSeparateProcessor, QueueEventDecoratorOptions, RequireOnlyOne,
};
pub use bullmq_rs::{
    BackoffStrategy, BullmqError, BullmqResult, Job, JobOptions, JobState, Queue, QueueBuilder,
    RedisConnection, Worker, WorkerBuilder, WorkerHandle, WorkerOptions,
};
pub use decorators::{
    InjectQueue, OnGlobalQueueActive, OnGlobalQueueCleaned, OnGlobalQueueCompleted,
    OnGlobalQueueDrained, OnGlobalQueueError, OnGlobalQueueEvent, OnGlobalQueueFailed,
    OnGlobalQueuePaused, OnGlobalQueueProgress, OnGlobalQueueRemoved, OnGlobalQueueResumed,
    OnGlobalQueueStalled, OnGlobalQueueWaiting, OnQueueActive, OnQueueCleaned, OnQueueCompleted,
    OnQueueDrained, OnQueueError, OnQueueEvent, OnQueueFailed, OnQueuePaused, OnQueueProgress,
    OnQueueRemoved, OnQueueResumed, OnQueueStalled, OnQueueWaiting, Process, ProcessOptions,
    Processor, ProcessorOptions,
};
pub use enums::{BullQueueEvents, BullQueueGlobalEvents};
pub use errors::MissingBullSharedConfigurationError;
pub use helpers::{ConditionalDepHolder, IConditionalDepHolder, createConditionalDepHolder};
pub use interfaces::{
    BullModuleAsyncOptions, BullModuleOptions, BullOptionsFactory, BullQueueAdvancedProcessor,
    BullQueueAdvancedSeparateProcessor, BullRootModuleOptions, SharedBullAsyncConfiguration,
    SharedBullConfigurationFactory,
};
pub use utils::{
    BULL_CONFIG_DEFAULT_TOKEN, getQueueOptionsToken, getQueueToken, getSharedConfigToken,
    isAdvancedProcessor, isAdvancedSeparateProcessor, isProcessorCallback, isSeparateProcessor,
};

/// Native Nest application integration using BullMQ Redis semantics.
#[cfg(feature = "native-bullmq")]
pub mod native;
