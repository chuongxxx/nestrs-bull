use crate::bull_types::{BullQueueProcessorCallback, BullQueueSeparateProcessor};

#[derive(Clone)]
pub struct BullQueueAdvancedProcessor {
    pub concurrency: Option<u32>,
    pub name: Option<String>,
    pub callback: BullQueueProcessorCallback,
}

impl std::fmt::Debug for BullQueueAdvancedProcessor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BullQueueAdvancedProcessor")
            .field("concurrency", &self.concurrency)
            .field("name", &self.name)
            .field("callback", &"<processor>")
            .finish()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BullQueueAdvancedSeparateProcessor {
    pub concurrency: Option<u32>,
    pub name: Option<String>,
    pub path: BullQueueSeparateProcessor,
}
