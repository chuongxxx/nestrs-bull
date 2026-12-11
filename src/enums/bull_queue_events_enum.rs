use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum BullQueueEvents {
    ERROR,
    WAITING,
    ACTIVE,
    STALLED,
    PROGRESS,
    COMPLETED,
    FAILED,
    PAUSED,
    RESUMED,
    CLEANED,
    DRAINED,
    REMOVED,
}

impl BullQueueEvents {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ERROR => "error",
            Self::WAITING => "waiting",
            Self::ACTIVE => "active",
            Self::STALLED => "stalled",
            Self::PROGRESS => "progress",
            Self::COMPLETED => "completed",
            Self::FAILED => "failed",
            Self::PAUSED => "paused",
            Self::RESUMED => "resumed",
            Self::CLEANED => "cleaned",
            Self::DRAINED => "drained",
            Self::REMOVED => "removed",
        }
    }
}

impl From<BullQueueEvents> for String {
    fn from(value: BullQueueEvents) -> Self {
        value.as_str().to_string()
    }
}
