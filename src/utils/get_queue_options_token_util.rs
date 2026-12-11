pub fn getQueueOptionsToken(name: Option<&str>) -> String {
    name.filter(|name| !name.is_empty())
        .map(|name| format!("BullQueueOptions_{name}"))
        .unwrap_or_else(|| "BullQueueOptions_default".to_string())
}
