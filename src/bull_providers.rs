use crate::bull_module::{Provider, ProviderKind};
use crate::bull_types::BullQueueProcessor;
use crate::interfaces::BullModuleOptions;
use crate::utils::{getQueueOptionsToken, getQueueToken};

#[derive(Clone, Debug)]
pub struct BullQueue {
    pub name: String,
    pub url: Option<String>,
    pub options: BullModuleOptions,
    pub processors: Vec<BullQueueProcessorRegistration>,
}

impl BullQueue {
    pub fn close(&self) {}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BullQueueProcessorRegistration {
    Callback {
        name: Option<String>,
        concurrency: Option<u32>,
    },
    Separate {
        name: Option<String>,
        concurrency: Option<u32>,
        path: String,
    },
}

pub fn buildQueue(options: BullModuleOptions) -> BullQueue {
    let queueName = options
        .name
        .clone()
        .unwrap_or_else(|| "default".to_string());
    let processors = options
        .processors
        .iter()
        .filter_map(register_processor)
        .collect();

    BullQueue {
        name: queueName,
        url: options.url.clone(),
        options,
        processors,
    }
}

pub fn createQueueOptionProviders(options: Vec<BullModuleOptions>) -> Vec<Provider> {
    options
        .into_iter()
        .map(|option| Provider {
            provide: getQueueOptionsToken(option.name.as_deref()),
            kind: ProviderKind::QueueOptions(option),
            inject: Vec::new(),
        })
        .collect()
}

pub fn createQueueProviders(options: Vec<BullModuleOptions>) -> Vec<Provider> {
    options
        .into_iter()
        .map(|option| Provider {
            provide: getQueueToken(option.name.as_deref()),
            kind: ProviderKind::Queue(buildQueue(option.clone())),
            inject: vec![getQueueOptionsToken(option.name.as_deref())],
        })
        .collect()
}

fn register_processor(processor: &BullQueueProcessor) -> Option<BullQueueProcessorRegistration> {
    match processor {
        BullQueueProcessor::Callback(_) => Some(BullQueueProcessorRegistration::Callback {
            name: None,
            concurrency: None,
        }),
        BullQueueProcessor::Advanced(processor) => Some(BullQueueProcessorRegistration::Callback {
            name: processor.name.clone(),
            concurrency: processor.concurrency,
        }),
        BullQueueProcessor::Separate(path) => Some(BullQueueProcessorRegistration::Separate {
            name: None,
            concurrency: None,
            path: path.clone(),
        }),
        BullQueueProcessor::AdvancedSeparate(processor) => {
            Some(BullQueueProcessorRegistration::Separate {
                name: processor.name.clone(),
                concurrency: processor.concurrency,
                path: processor.path.clone(),
            })
        }
    }
}
