//! Native Nest BullMQ integration. The pre-existing Bull metadata API is unchanged.
#![allow(non_snake_case)]

pub use bullmq_native::options::RedisConnectionOptions;
pub use bullmq_native::types::{KeepJobs, RemoveOnFinish};
pub use bullmq_native::{Error as BullmqError, Job, JobOptions};
use bullmq_native::{Queue, QueueOptions, Worker, WorkerOptions};
use nest_core::{
    hooks::NativeLifecycle,
    injector::{
        instance_wrapper::{DependencySpec, InjectionToken, NativeConstructor, Provider},
        module::ProviderRegistration,
    },
    interfaces::module_definition_interface::{
        AsyncModuleOptions, ModuleDefinition, ModuleMetadata, NativeProvider,
    },
};
use serde_json::Value;
use std::{future::Future, pin::Pin, sync::Arc};
use tokio::sync::{Mutex, RwLock};

pub struct BullSettings {
    connection: RedisConnectionOptions,
    prefix: String,
}

impl BullSettings {
    /// A Redis URL, e.g. `redis://127.0.0.1:6379`, supplied through application config.
    pub fn new(redis_url: impl Into<String>) -> Self {
        Self {
            connection: RedisConnectionOptions {
                url: redis_url.into(),
                ..Default::default()
            },
            prefix: "bull".into(),
        }
    }

    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }
}

/// Native injection token using the same name as NestJS.
pub fn getQueueToken(name: &str) -> InjectionToken {
    InjectionToken::named(crate::getQueueToken(Some(name)))
}

pub struct NamedQueue {
    queue: RwLock<Option<Queue>>,
}

impl NamedQueue {
    pub async fn add(
        &self,
        name: &str,
        data: Value,
        options: Option<JobOptions>,
    ) -> Result<Job, BullmqError> {
        self.queue
            .read()
            .await
            .as_ref()
            .ok_or_else(|| BullmqError::ConnectionClosed)?
            .add(name, data)
            .options(options.unwrap_or_default())
            .await
    }

    pub async fn get_job(&self, id: &str) -> Result<Option<Job>, BullmqError> {
        self.queue
            .read()
            .await
            .as_ref()
            .ok_or_else(|| BullmqError::ConnectionClosed)?
            .get_job(id)
            .await
    }
}

pub type ProcessResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;
pub type ProcessFuture<'a> = Pin<Box<dyn Future<Output = ProcessResult> + Send + 'a>>;

/// A Nest-managed singleton receives one job at a time for each registration.
pub trait WorkerHost: Send + Sync + 'static {
    fn process(&self, job: Job) -> ProcessFuture<'_>;
}

#[derive(Default)]
pub struct BullMqModule;

struct RunningWorker<W> {
    name: String,
    settings: Arc<BullSettings>,
    host: Arc<W>,
    handle: Mutex<Option<Worker>>,
}

impl BullMqModule {
    pub fn forRootAsync(options: AsyncModuleOptions<BullSettings>) -> ModuleDefinition {
        let mut module = ModuleMetadata::new::<Self>("BullMqModule");
        let token = InjectionToken::of::<BullSettings>();
        module.global = true;
        module.exports.push(token.clone());
        module.registerAsync(token, options)
    }

    pub fn registerQueue(name: impl Into<String>) -> ModuleDefinition {
        Self::registerQueueWithOptions(name, JobOptions::default())
    }

    pub fn registerQueueWithOptions(
        name: impl Into<String>,
        defaults: JobOptions,
    ) -> ModuleDefinition {
        let name = name.into();
        let dep = InjectionToken::of::<BullSettings>();
        let token = getQueueToken(&name);
        let provider = NativeProvider::new(ProviderRegistration::custom(
            token.clone(),
            "NamedQueue",
            Provider::Factory {
                inject: vec![dep.clone()],
            },
        ))
        .with_constructor(NativeConstructor {
            dependencies: vec![DependencySpec::required(dep)],
            properties: vec![],
            factory: Arc::new(move |args| {
                let name = name.clone();
                let defaults = defaults.clone();
                Box::pin(async move {
                    let settings = args
                        .into_iter()
                        .next()
                        .flatten()
                        .ok_or("Bull settings missing")?
                        .downcast::<BullSettings>()
                        .map_err(|_| "incorrect Bull settings type")?;
                    let queue = Queue::with_options(
                        &name,
                        QueueOptions::new()
                            .connection(settings.connection.clone())
                            .prefix(settings.prefix.clone())
                            .default_job_options(defaults),
                    )
                    .await
                    .map_err(|_| "could not connect the BullMQ queue")?;
                    Ok(Arc::new(NamedQueue {
                        queue: RwLock::new(Some(queue)),
                    }) as _)
                })
            }),
        })
        .with_lifecycle(NativeLifecycle {
            onApplicationShutdown: Some(Arc::new(|instance, _| {
                Box::pin(async move {
                    let queue = instance
                        .downcast::<NamedQueue>()
                        .map_err(|_| "incorrect queue shutdown provider")?;
                    if let Some(connection) = queue.queue.write().await.take() {
                        connection.close().await;
                    }
                    Ok(())
                })
            })),
            ..Default::default()
        });
        let mut module = ModuleMetadata::new::<Self>("BullMqQueueModule");
        module.providers.push(provider);
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }

    /// Register a provider from an imported module as the processor for a named queue.
    /// A worker registers only once per application (name + concrete owner type).
    pub fn registerWorker<W: WorkerHost>(
        name: impl Into<String>,
        owner_module: ModuleDefinition,
    ) -> ModuleDefinition {
        let name = name.into();
        let deps = [
            InjectionToken::of::<BullSettings>(),
            InjectionToken::of::<W>(),
        ];
        let token = InjectionToken::named(format!(
            "BullMQ:worker:{name:?}:{}",
            std::any::type_name::<W>()
        ));
        let provider = NativeProvider::new(ProviderRegistration::custom(
            token,
            "BullMQWorker",
            Provider::Factory {
                inject: deps.to_vec(),
            },
        ))
        .with_constructor(NativeConstructor::sync(
            deps.into_iter().map(DependencySpec::required).collect(),
            move |args| {
                let mut args = args.into_iter().flatten();
                let settings = args
                    .next()
                    .ok_or("Bull settings missing")?
                    .downcast::<BullSettings>()
                    .map_err(|_| "incorrect Bull settings type")?;
                let host = args
                    .next()
                    .ok_or("WorkerHost missing")?
                    .downcast::<W>()
                    .map_err(|_| "incorrect WorkerHost type")?;
                Ok(Arc::new(RunningWorker {
                    name: name.clone(),
                    settings,
                    host,
                    handle: Mutex::new(None),
                }))
            },
        ))
        .with_lifecycle(NativeLifecycle {
            onApplicationBootstrap: Some(Arc::new(|instance, _| {
                Box::pin(async move {
                    let running = instance
                        .downcast::<RunningWorker<W>>()
                        .map_err(|_| "incorrect worker bootstrap provider")?;
                    let mut handle = running.handle.lock().await;
                    if handle.is_none() {
                        let host = running.host.clone();
                        *handle = Some(
                            Worker::with_options(
                                &running.name,
                                move |job: Job, _cancellation| {
                                    let host = host.clone();
                                    async move {
                                        host.process(job).await.map_err(|_| {
                                            BullmqError::ProcessingError(
                                                "Nest job processor failed".into(),
                                            )
                                        })?;
                                        Ok(Value::Null)
                                    }
                                },
                                WorkerOptions::new()
                                    .connection(running.settings.connection.clone())
                                    .prefix(running.settings.prefix.clone())
                                    .concurrency(1),
                            )
                            .await
                            .map_err(|_| "could not start the BullMQ worker")?,
                        );
                    }
                    Ok(())
                })
            })),
            // Drain before application-shutdown hooks close producer connections.
            beforeApplicationShutdown: Some(Arc::new(|instance, _| {
                Box::pin(async move {
                    let running = instance
                        .downcast::<RunningWorker<W>>()
                        .map_err(|_| "incorrect worker shutdown provider")?;
                    if let Some(handle) = running.handle.lock().await.take() {
                        handle
                            .close(30_000)
                            .await
                            .map_err(|_| "could not stop the BullMQ worker")?;
                    }
                    Ok(())
                })
            })),
            ..Default::default()
        });
        let mut module = ModuleMetadata::new::<Self>("BullMqWorkerModule");
        module.imports.push(owner_module);
        module.providers.push(provider);
        ModuleDefinition::dynamic_module(module)
    }
}
