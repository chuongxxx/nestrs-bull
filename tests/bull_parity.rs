use bull::{
    BULL_CONFIG_DEFAULT_TOKEN, BullModule, BullQueueEvents, BullQueueGlobalEvents, InjectQueue,
    OnQueueCompleted, Process, Processor, getQueueOptionsToken, getQueueToken,
    getSharedConfigToken,
};

#[test]
fn token_helpers_match_upstream_strings() {
    assert_eq!(getQueueToken(None), "BullQueue_default");
    assert_eq!(getQueueToken(Some("email")), "BullQueue_email");
    assert_eq!(getQueueOptionsToken(None), "BullQueueOptions_default");
    assert_eq!(
        getQueueOptionsToken(Some("email")),
        "BullQueueOptions_email"
    );
    assert_eq!(BULL_CONFIG_DEFAULT_TOKEN, "BULL_CONFIG(default)");
    assert_eq!(getSharedConfigToken(None), "BULL_CONFIG(default)");
    assert_eq!(getSharedConfigToken(Some("fast")), "BULL_CONFIG(fast)");
}

#[test]
fn decorator_metadata_keeps_upstream_values() {
    assert_eq!(InjectQueue(Some("mail")).token, "BullQueue_mail");
    assert_eq!(Processor("mail").options.name.as_deref(), Some("mail"));
    assert_eq!(Process("send").options.name.as_deref(), Some("send"));
    assert_eq!(
        OnQueueCompleted(None).eventName.as_str(),
        BullQueueEvents::COMPLETED.as_str()
    );
    assert_eq!(BullQueueGlobalEvents::FAILED.as_str(), "global:failed");
}

#[test]
fn module_registration_exports_queue_provider() {
    let module = BullModule::registerQueue(vec![bull::BullModuleOptions {
        name: Some("mail".to_string()),
        ..Default::default()
    }]);
    assert_eq!(module.module, "BullModule");
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == "BullQueue_mail")
    );
    assert!(module.exports.iter().any(|p| p.provide == "BullQueue_mail"));
}
