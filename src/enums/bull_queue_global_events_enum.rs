use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum BullQueueGlobalEvents {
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

impl BullQueueGlobalEvents {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ERROR => "global:error",
            Self::WAITING => "global:waiting",
            Self::ACTIVE => "global:active",
            Self::STALLED => "global:stalled",
            Self::PROGRESS => "global:progress",
            Self::COMPLETED => "global:completed",
            Self::FAILED => "global:failed",
            Self::PAUSED => "global:paused",
            Self::RESUMED => "global:resumed",
            Self::CLEANED => "global:cleaned",
            Self::DRAINED => "global:drained",
            Self::REMOVED => "global:removed",
        }
    }
}

impl From<BullQueueGlobalEvents> for String {
    fn from(value: BullQueueGlobalEvents) -> Self {
        value.as_str().to_string()
    }
}
