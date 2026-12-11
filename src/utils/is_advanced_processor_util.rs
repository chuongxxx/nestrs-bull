use crate::bull_types::BullQueueProcessor;

pub fn isAdvancedProcessor(processor: &BullQueueProcessor) -> bool {
    matches!(processor, BullQueueProcessor::Advanced(_))
}
