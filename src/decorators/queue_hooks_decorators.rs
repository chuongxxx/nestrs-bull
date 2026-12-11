use crate::bull_types::{BullQueueEvent, BullQueueEventOptions};
use crate::enums::{BullQueueEvents, BullQueueGlobalEvents};

pub fn OnQueueEvent(eventNameOrOptions: impl Into<BullQueueEventOptions>) -> BullQueueEventOptions {
    eventNameOrOptions.into()
}

pub fn OnQueueError(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::ERROR.as_str())
}

pub fn OnQueueWaiting(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::WAITING.as_str())
}

pub fn OnQueueActive(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::ACTIVE.as_str())
}

pub fn OnQueueStalled(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::STALLED.as_str())
}

pub fn OnQueueProgress(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::PROGRESS.as_str())
}

pub fn OnQueueCompleted(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::COMPLETED.as_str())
}

pub fn OnQueueFailed(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::FAILED.as_str())
}

pub fn OnQueuePaused(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::PAUSED.as_str())
}

pub fn OnQueueResumed(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::RESUMED.as_str())
}

pub fn OnQueueCleaned(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::CLEANED.as_str())
}

pub fn OnQueueDrained(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::DRAINED.as_str())
}

pub fn OnQueueRemoved(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueEvents::REMOVED.as_str())
}

pub fn OnGlobalQueueEvent(
    eventNameOrOptions: impl Into<BullQueueEventOptions>,
) -> BullQueueEventOptions {
    eventNameOrOptions.into()
}

pub fn OnGlobalQueueError(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::ERROR.as_str())
}

pub fn OnGlobalQueueWaiting(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::WAITING.as_str())
}

pub fn OnGlobalQueueActive(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::ACTIVE.as_str())
}

pub fn OnGlobalQueueStalled(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::STALLED.as_str())
}

pub fn OnGlobalQueueProgress(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::PROGRESS.as_str())
}

pub fn OnGlobalQueueCompleted(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::COMPLETED.as_str())
}

pub fn OnGlobalQueueFailed(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::FAILED.as_str())
}

pub fn OnGlobalQueuePaused(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::PAUSED.as_str())
}

pub fn OnGlobalQueueResumed(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::RESUMED.as_str())
}

pub fn OnGlobalQueueCleaned(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::CLEANED.as_str())
}

pub fn OnGlobalQueueDrained(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::DRAINED.as_str())
}

pub fn OnGlobalQueueRemoved(options: Option<BullQueueEventOptions>) -> BullQueueEventOptions {
    with_event(options, BullQueueGlobalEvents::REMOVED.as_str())
}

fn with_event(options: Option<BullQueueEventOptions>, event: &str) -> BullQueueEventOptions {
    let mut options = options.unwrap_or_else(|| BullQueueEventOptions::new(event));
    options.eventName = BullQueueEvent::from(event);
    options
}

impl From<BullQueueEvent> for BullQueueEventOptions {
    fn from(eventName: BullQueueEvent) -> Self {
        BullQueueEventOptions::new(eventName)
    }
}

impl From<&str> for BullQueueEventOptions {
    fn from(eventName: &str) -> Self {
        BullQueueEventOptions::new(eventName)
    }
}
