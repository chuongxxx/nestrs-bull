use bull::decorators::BullMethodMetadata;

#[bull::QueueProcessor("audio")]
impl AudioProcessor {
    #[Process("transcode")]
    fn transcode() {}

    #[OnQueueCompleted]
    fn completed() {}
}

struct AudioProcessor;

#[test]
fn queue_processor_macro_collects_process_and_event_metadata() {
    let metadata = AudioProcessor::queue_metadata();
    assert_eq!(
        metadata[0].1,
        BullMethodMetadata::Process {
            queue: "audio".to_string(),
            name: "transcode".to_string()
        }
    );
    assert_eq!(
        metadata[1].1,
        BullMethodMetadata::Event {
            queue: "audio".to_string(),
            event: "OnQueueCompleted".to_string()
        }
    );
}
