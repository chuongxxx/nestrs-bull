use std::any::{Any, TypeId};
use std::collections::HashMap;

use crate::bull_constants::{
    BULL_MODULE_ON_QUEUE_EVENT, BULL_MODULE_QUEUE, BULL_MODULE_QUEUE_PROCESS,
};
use crate::bull_types::BullQueueEventOptions;
use crate::decorators::{ProcessOptions, ProcessorOptions};

#[derive(Clone, Debug, Default)]
pub struct BullMetadataAccessor {
    queue_components: HashMap<TypeId, ProcessorOptions>,
    processors: HashMap<String, ProcessOptions>,
    listeners: HashMap<String, BullQueueEventOptions>,
}

impl BullMetadataAccessor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn metadata_keys() -> [&'static str; 3] {
        [
            BULL_MODULE_QUEUE,
            BULL_MODULE_QUEUE_PROCESS,
            BULL_MODULE_ON_QUEUE_EVENT,
        ]
    }

    pub fn setQueueComponentMetadata<T: Any>(&mut self, metadata: ProcessorOptions) {
        self.queue_components.insert(TypeId::of::<T>(), metadata);
    }

    pub fn setProcessMetadata(&mut self, target: impl Into<String>, metadata: ProcessOptions) {
        self.processors.insert(target.into(), metadata);
    }

    pub fn setListenerMetadata(
        &mut self,
        target: impl Into<String>,
        metadata: BullQueueEventOptions,
    ) {
        self.listeners.insert(target.into(), metadata);
    }

    pub fn isQueueComponent<T: Any>(&self) -> bool {
        self.queue_components.contains_key(&TypeId::of::<T>())
    }

    pub fn isProcessor(&self, target: &str) -> bool {
        self.processors.contains_key(target)
    }

    pub fn isListener(&self, target: &str) -> bool {
        self.listeners.contains_key(target)
    }

    pub fn getQueueComponentMetadata<T: Any>(&self) -> Option<&ProcessorOptions> {
        self.queue_components.get(&TypeId::of::<T>())
    }

    pub fn getProcessMetadata(&self, target: &str) -> Option<&ProcessOptions> {
        self.processors.get(target)
    }

    pub fn getListenerMetadata(&self, target: &str) -> Option<&BullQueueEventOptions> {
        self.listeners.get(target)
    }
}
