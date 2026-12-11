use crate::bull_types::BullQueueProcessor;

pub fn isProcessorCallback(processor: &BullQueueProcessor) -> bool {
    matches!(processor, BullQueueProcessor::Callback(_))
}
