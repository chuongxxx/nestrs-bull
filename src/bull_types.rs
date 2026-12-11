use std::fmt;
use std::sync::Arc;

use bullmq_rs::Job;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::interfaces::{BullQueueAdvancedProcessor, BullQueueAdvancedSeparateProcessor};

pub type RequireOnlyOne<T> = T;
pub type BullQueueProcessorCallback =
    Arc<dyn Fn(Job<Value>) -> Result<(), String> + Send + Sync + 'static>;
pub type BullQueueSeparateProcessor = String;

#[derive(Clone)]
pub enum BullQueueProcessor {
    Callback(BullQueueProcessorCallback),
    Advanced(BullQueueAdvancedProcessor),
    Separate(BullQueueSeparateProcessor),
    AdvancedSeparate(BullQueueAdvancedSeparateProcessor),
}

impl fmt::Debug for BullQueueProcessor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Callback(_) => f.write_str("Callback(<processor>)"),
            Self::Advanced(processor) => f.debug_tuple("Advanced").field(processor).finish(),
            Self::Separate(path) => f.debug_tuple("Separate").field(path).finish(),
            Self::AdvancedSeparate(processor) => {
                f.debug_tuple("AdvancedSeparate").field(processor).finish()
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum BullQueueEvent {
    Error,
    Waiting,
    Active,
    Stalled,
    Progress,
    Completed,
    Failed,
    Paused,
    Resumed,
    Cleaned,
    Drained,
    Removed,
    GlobalError,
    GlobalWaiting,
    GlobalActive,
    GlobalStalled,
    GlobalProgress,
    GlobalCompleted,
    GlobalFailed,
    GlobalPaused,
    GlobalResumed,
    GlobalCleaned,
    GlobalDrained,
    GlobalRemoved,
    Custom(String),
}

impl BullQueueEvent {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Error => "error",
            Self::Waiting => "waiting",
            Self::Active => "active",
            Self::Stalled => "stalled",
            Self::Progress => "progress",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Paused => "paused",
            Self::Resumed => "resumed",
            Self::Cleaned => "cleaned",
            Self::Drained => "drained",
            Self::Removed => "removed",
            Self::GlobalError => "global:error",
            Self::GlobalWaiting => "global:waiting",
            Self::GlobalActive => "global:active",
            Self::GlobalStalled => "global:stalled",
            Self::GlobalProgress => "global:progress",
            Self::GlobalCompleted => "global:completed",
            Self::GlobalFailed => "global:failed",
            Self::GlobalPaused => "global:paused",
            Self::GlobalResumed => "global:resumed",
            Self::GlobalCleaned => "global:cleaned",
            Self::GlobalDrained => "global:drained",
            Self::GlobalRemoved => "global:removed",
            Self::Custom(event) => event.as_str(),
        }
    }
}

impl From<&str> for BullQueueEvent {
    fn from(value: &str) -> Self {
        match value {
            "error" => Self::Error,
            "waiting" => Self::Waiting,
            "active" => Self::Active,
            "stalled" => Self::Stalled,
            "progress" => Self::Progress,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "paused" => Self::Paused,
            "resumed" => Self::Resumed,
            "cleaned" => Self::Cleaned,
            "drained" => Self::Drained,
            "removed" => Self::Removed,
            "global:error" => Self::GlobalError,
            "global:waiting" => Self::GlobalWaiting,
            "global:active" => Self::GlobalActive,
            "global:stalled" => Self::GlobalStalled,
            "global:progress" => Self::GlobalProgress,
            "global:completed" => Self::GlobalCompleted,
            "global:failed" => Self::GlobalFailed,
            "global:paused" => Self::GlobalPaused,
            "global:resumed" => Self::GlobalResumed,
            "global:cleaned" => Self::GlobalCleaned,
            "global:drained" => Self::GlobalDrained,
            "global:removed" => Self::GlobalRemoved,
            other => Self::Custom(other.to_string()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BullQueueEventOptions {
    pub eventName: BullQueueEvent,
    pub name: Option<String>,
    pub id: Option<String>,
}

impl BullQueueEventOptions {
    pub fn new(eventName: impl Into<BullQueueEvent>) -> Self {
        Self {
            eventName: eventName.into(),
            name: None,
            id: None,
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self.id = None;
        self
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self.name = None;
        self
    }
}

pub type QueueEventDecoratorOptions = BullQueueEventOptions;
