#![cfg(feature = "native-bullmq")]

use bull::native::{
    BullMqModule, BullSettings, Job, JobOptions, KeepJobs, NamedQueue, ProcessFuture,
    RemoveOnFinish, WorkerHost, getQueueToken,
};
use nest_core::{
    Injectable, Module, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        ModuleDefinition, ModuleMetadata, NativeModule, NativeProvider,
    },
};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Notify;

struct Config(String, String, AtomicUsize);

fn config(url: String, prefix: String, calls: Arc<Config>) -> ModuleDefinition {
    #[derive(Default)]
    struct ConfigModule;
    let mut module = ModuleMetadata::new::<ConfigModule>("Config");
    assert_eq!(url, calls.0);
    assert_eq!(prefix, calls.1);
    let token = InjectionToken::of::<Config>();
    module
        .providers
        .push(NativeProvider::value(token.clone(), "Config", calls));
    module.exports.push(token);
    ModuleDefinition::static_module(module)
}

#[derive(Default)]
struct Host {
    completed: AtomicUsize,
    peak: AtomicUsize,
    running: AtomicUsize,
    started: Notify,
    release: Notify,
}

#[Injectable]
impl Host {}

impl WorkerHost for Host {
    fn process(&self, job: Job) -> ProcessFuture<'_> {
        Box::pin(async move {
            assert_eq!(job.name(), "media-job");
            let active = self.running.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(active, Ordering::SeqCst);
            if job.data()["hold"] == true {
                self.started.notify_one();
                self.release.notified().await;
            } else {
                tokio::time::sleep(Duration::from_millis(40)).await;
            }
            self.running.fetch_sub(1, Ordering::SeqCst);
            if job.data()["fail"] == true {
                return Err(std::io::Error::other("synthetic job failure").into());
            }
            self.completed.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    }
}

#[derive(Default)]
#[Module(providers = [Host], exports = [Host])]
struct Workers;

struct Producer(Arc<NamedQueue>);

#[Injectable]
impl Producer {
    fn new(#[Inject(token = getQueueToken("media"))] queue: Arc<NamedQueue>) -> Self {
        Self(queue)
    }
}

#[derive(Default)]
#[Module(imports = [BullMqModule::registerQueue("media")], providers = [Producer], exports = [Producer])]
struct Feature;

#[tokio::test]
#[ignore = "Requires an isolated loopback Redis fixture (NESTRS_BULL_FIXTURE_URL)"]
async fn drains_redis_worker_and_closes_named_producer_via_native_nest_lifecycle() {
    let url = std::env::var("NESTRS_BULL_FIXTURE_URL").expect("isolated loopback Redis URL");
    assert!(
        url.starts_with("redis://127.0.0.1:")
            && url["redis://127.0.0.1:".len()..].parse::<u16>().is_ok()
    );
    let prefix = format!(
        "nest-fixture-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let settings = Arc::new(Config(url.clone(), prefix.clone(), AtomicUsize::new(0)));
    #[derive(Default)]
    struct Root;
    let mut root = ModuleMetadata::new::<Root>("Root");
    let mut factory =
        nest_core::interfaces::module_definition_interface::AsyncModuleOptions::useExisting(
            InjectionToken::of::<Config>(),
            async |config: Arc<Config>| -> Result<BullSettings, String> {
                config.2.fetch_add(1, Ordering::SeqCst);
                Ok(BullSettings::new(config.0.clone()).with_prefix(config.1.clone()))
            },
        );
    factory.imports.push(config(url, prefix, settings.clone()));
    root.imports = vec![
        BullMqModule::forRootAsync(factory),
        Feature::definition(),
        BullMqModule::registerWorker::<Host>("media", Workers::definition()),
    ];
    let app = NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let producer = app
        .get(&InjectionToken::of::<Producer>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Producer>()
        .unwrap();
    let host = app
        .get(&InjectionToken::of::<Host>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Host>()
        .unwrap();
    assert_eq!(settings.2.load(Ordering::SeqCst), 1);
    let a = producer
        .0
        .add("media-job", json!({"hold": false}), None)
        .await
        .unwrap();
    let b = producer
        .0
        .add("media-job", json!({"hold": false}), None)
        .await
        .unwrap();
    assert_ne!(a.id(), b.id());
    tokio::time::timeout(Duration::from_secs(8), async {
        while host.completed.load(Ordering::SeqCst) < 2 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("two real Redis jobs should finish");
    let held = producer
        .0
        .add("media-job", json!({"hold": true}), None)
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(8), host.started.notified())
        .await
        .unwrap();
    let release_when_draining = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(host.completed.load(Ordering::SeqCst), 2);
        host.release.notify_one();
    };
    let close = async {
        app.close(None).await.unwrap();
        assert_eq!(
            host.completed.load(Ordering::SeqCst),
            3,
            "close must drain the active job"
        );
    };
    tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(close, release_when_draining);
    })
    .await
    .unwrap();
    assert_eq!(host.peak.load(Ordering::SeqCst), 1);
    assert!(producer.0.get_job(held.id()).await.is_err());
    assert!(
        producer
            .0
            .add("media-job", json!(null), None)
            .await
            .is_err()
    );
}

#[tokio::test]
#[ignore = "Requires disposable Redis and the pinned Node interoperability fixture"]
async fn exchanges_native_jobs_with_node_bullmq() {
    let url = std::env::var("NESTRS_BULL_FIXTURE_URL").expect("isolated loopback Redis URL");
    assert!(
        url.strip_prefix("redis://127.0.0.1:")
            .and_then(|port| port.parse::<u16>().ok())
            .is_some()
    );
    let prefix = std::env::var("NESTRS_BULL_WIRE_FIXTURE_PREFIX").expect("isolated fixture prefix");
    assert!(prefix.starts_with("nest-bull-wire-fixture-"));
    let settings = Arc::new(Config(url.clone(), prefix.clone(), AtomicUsize::new(0)));
    let mut options =
        nest_core::interfaces::module_definition_interface::AsyncModuleOptions::useExisting(
            InjectionToken::of::<Config>(),
            async |config: Arc<Config>| -> Result<BullSettings, String> {
                Ok(BullSettings::new(config.0.clone()).with_prefix(config.1.clone()))
            },
        );
    options.imports.push(config(url, prefix, settings));
    #[derive(Default)]
    struct Root;
    let mut root = ModuleMetadata::new::<Root>("CrossLanguageRoot");
    root.imports = vec![
        BullMqModule::forRootAsync(options),
        BullMqModule::registerQueue("node"),
        BullMqModule::registerWorker::<Host>("media", Workers::definition()),
    ];
    let app = NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let node = app
        .get(&getQueueToken("node"), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<NamedQueue>()
        .unwrap();
    let host = app
        .get(&InjectionToken::of::<Host>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Host>()
        .unwrap();

    let sent = node
        .add(
            "cross-language",
            json!({"source":"rust","message":"Tiếng Việt"}),
            None,
        )
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(18), async {
        loop {
            let received = node.get_job(sent.id()).await.unwrap().unwrap();
            let node_completed = serde_json::from_str::<Value>(received.returnvalue())
                .is_ok_and(|result| result == json!({"processor":"node"}));
            if node_completed && host.completed.load(Ordering::SeqCst) == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("Rust and Node workers must both process the transferred jobs");
    app.close(None).await.unwrap();
}

#[tokio::test]
#[ignore = "Requires isolated loopback Redis; verifies real retention"]
async fn official_backend_enforces_complete_count_and_age_in_redis() {
    let url = std::env::var("NESTRS_BULL_FIXTURE_URL").expect("isolated loopback Redis URL");
    assert!(
        url.strip_prefix("redis://127.0.0.1:")
            .and_then(|n| n.parse::<u16>().ok())
            .is_some()
    );
    let prefix = format!(
        "nest-fixture-retention-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let settings = Arc::new(Config(url.clone(), prefix.clone(), AtomicUsize::new(0)));
    let mut options =
        nest_core::interfaces::module_definition_interface::AsyncModuleOptions::useExisting(
            InjectionToken::of::<Config>(),
            async |cfg: Arc<Config>| -> Result<BullSettings, String> {
                Ok(BullSettings::new(cfg.0.clone()).with_prefix(cfg.1.clone()))
            },
        );
    options.imports.push(config(url, prefix, settings));
    let policy = |age| JobOptions {
        remove_on_complete: Some(RemoveOnFinish::Bool(true)),
        remove_on_fail: Some(RemoveOnFinish::Options(KeepJobs {
            count: Some(10),
            age: Some(age),
            limit: None,
        })),
        ..Default::default()
    };
    #[derive(Default)]
    struct Root;
    let mut root = ModuleMetadata::new::<Root>("RetentionRoot");
    root.imports = vec![
        BullMqModule::forRootAsync(options),
        BullMqModule::registerQueueWithOptions("count-policy", policy(86_400)),
        BullMqModule::registerQueueWithOptions("age-policy", policy(1)),
        BullMqModule::registerWorker::<Host>("count-policy", Workers::definition()),
        BullMqModule::registerWorker::<Host>("age-policy", Workers::definition()),
    ];
    let app = NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        NestFactoryOptions::embedded(),
    )
    .await
    .unwrap();
    let resolve = |name| {
        app.get(&getQueueToken(name), None)
            .unwrap()
            .one()
            .unwrap()
            .downcast::<NamedQueue>()
            .unwrap()
    };
    let count = resolve("count-policy");
    let age = resolve("age-policy");
    let host = app
        .get(&InjectionToken::of::<Host>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Host>()
        .unwrap();

    let completed = count
        .add("media-job", json!({"hold":false}), None)
        .await
        .unwrap();
    assert_eq!(
        serde_json::to_value(completed.opts()).unwrap()["removeOnComplete"],
        true
    );
    assert_eq!(
        serde_json::to_value(completed.opts()).unwrap()["removeOnFail"],
        json!({"age":86400,"count":10})
    );
    tokio::time::timeout(Duration::from_secs(8), async {
        while host.completed.load(Ordering::SeqCst) == 0
            || count.get_job(completed.id()).await.unwrap().is_some()
        {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("successful job must be removed");

    async fn wait_failure(queue: &NamedQueue, id: &str) {
        tokio::time::timeout(Duration::from_secs(8), async {
            loop {
                if let Some(job) = queue.get_job(id).await.unwrap() {
                    if job.is_failed().await.unwrap() {
                        assert_eq!(job.failed_reason(), "Nest job processor failed");
                        break;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("job should be marked failed in Redis");
    }
    let mut ids = Vec::new();
    for _ in 0..12 {
        let failed = count
            .add("media-job", json!({"fail":true}), None)
            .await
            .unwrap();
        wait_failure(&count, failed.id()).await;
        ids.push(failed.id().to_owned());
    }
    for (idx, id) in ids.iter().enumerate() {
        assert_eq!(
            count.get_job(id).await.unwrap().is_some(),
            idx >= 2,
            "failed history must retain exactly newest ten"
        );
    }
    let old = age
        .add("media-job", json!({"fail":true}), None)
        .await
        .unwrap();
    wait_failure(&age, old.id()).await;
    tokio::time::sleep(Duration::from_millis(1300)).await;
    let new = age
        .add("media-job", json!({"fail":true}), None)
        .await
        .unwrap();
    wait_failure(&age, new.id()).await;
    assert!(
        age.get_job(old.id()).await.unwrap().is_none(),
        "aged failure removed when next job finishes"
    );
    assert!(age.get_job(new.id()).await.unwrap().is_some());
    app.close(None).await.unwrap();
}
