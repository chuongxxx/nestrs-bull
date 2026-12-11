use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bull_module::{ModuleImport, Provider};
use crate::bull_types::BullQueueProcessor;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BullRootModuleOptions {
    pub url: Option<String>,
    #[serde(flatten)]
    pub queue_options: Value,
}

#[derive(Clone, Debug, Default)]
pub struct BullModuleOptions {
    pub url: Option<String>,
    pub name: Option<String>,
    pub configKey: Option<String>,
    pub processors: Vec<BullQueueProcessor>,
    pub queue_options: Value,
}

impl From<BullRootModuleOptions> for BullModuleOptions {
    fn from(value: BullRootModuleOptions) -> Self {
        Self {
            url: value.url,
            name: None,
            configKey: None,
            processors: Vec::new(),
            queue_options: value.queue_options,
        }
    }
}

pub trait BullOptionsFactory: Send + Sync {
    fn createBullOptions(&self) -> BullModuleOptions;
}

pub type BullOptionsFactoryFn = Arc<dyn Fn() -> BullModuleOptions + Send + Sync + 'static>;

#[derive(Clone, Default)]
pub struct BullModuleAsyncOptions {
    pub imports: Vec<ModuleImport>,
    pub name: Option<String>,
    pub configKey: Option<String>,
    pub useExisting: Option<String>,
    pub useClass: Option<String>,
    pub useFactory: Option<BullOptionsFactoryFn>,
    pub inject: Vec<String>,
    pub extraProviders: Vec<Provider>,
}
