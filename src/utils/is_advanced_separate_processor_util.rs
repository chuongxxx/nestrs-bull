use crate::bull_types::BullQueueProcessor;

pub fn isAdvancedSeparateProcessor(processor: &BullQueueProcessor) -> bool {
    matches!(processor, BullQueueProcessor::AdvancedSeparate(_))
}
