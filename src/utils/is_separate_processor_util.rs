use crate::bull_types::BullQueueProcessor;

pub fn isSeparateProcessor(processor: &BullQueueProcessor) -> bool {
    matches!(processor, BullQueueProcessor::Separate(_))
}
