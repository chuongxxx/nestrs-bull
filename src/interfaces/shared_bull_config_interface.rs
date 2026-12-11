use std::sync::Arc;

use crate::bull_module::{ModuleImport, Provider};
use crate::interfaces::BullRootModuleOptions;

pub trait SharedBullConfigurationFactory: Send + Sync {
    fn createSharedConfiguration(&self) -> BullRootModuleOptions;
}

pub type SharedBullConfigurationFactoryFn =
    Arc<dyn Fn() -> BullRootModuleOptions + Send + Sync + 'static>;

#[derive(Clone, Default)]
pub struct SharedBullAsyncConfiguration {
    pub imports: Vec<ModuleImport>,
    pub useExisting: Option<String>,
    pub useClass: Option<String>,
    pub useFactory: Option<SharedBullConfigurationFactoryFn>,
    pub inject: Vec<String>,
    pub extraProviders: Vec<Provider>,
}
