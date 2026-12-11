mod inject_queue_decorator;
mod process_decorator;
mod processor_decorator;
mod queue_hooks_decorators;

pub use inject_queue_decorator::InjectQueue;
pub use process_decorator::{Process, ProcessOptions};
pub use processor_decorator::{Processor, ProcessorOptions};
pub use queue_hooks_decorators::{
    OnGlobalQueueActive, OnGlobalQueueCleaned, OnGlobalQueueCompleted, OnGlobalQueueDrained,
    OnGlobalQueueError, OnGlobalQueueEvent, OnGlobalQueueFailed, OnGlobalQueuePaused,
    OnGlobalQueueProgress, OnGlobalQueueRemoved, OnGlobalQueueResumed, OnGlobalQueueStalled,
    OnGlobalQueueWaiting, OnQueueActive, OnQueueCleaned, OnQueueCompleted, OnQueueDrained,
    OnQueueError, OnQueueEvent, OnQueueFailed, OnQueuePaused, OnQueueProgress, OnQueueRemoved,
    OnQueueResumed, OnQueueStalled, OnQueueWaiting,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BullMethodMetadata {
    Process { queue: String, name: String },
    Event { queue: String, event: String },
}

impl BullMethodMetadata {
    pub fn process(queue: impl Into<String>, name: impl Into<String>) -> Self {
        Self::Process {
            queue: queue.into(),
            name: name.into(),
        }
    }

    pub fn event(queue: impl Into<String>, event: impl Into<String>) -> Self {
        Self::Event {
            queue: queue.into(),
            event: event.into(),
        }
    }
}
