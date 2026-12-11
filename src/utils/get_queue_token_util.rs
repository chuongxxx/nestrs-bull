pub fn getQueueToken(name: Option<&str>) -> String {
    name.filter(|name| !name.is_empty())
        .map(|name| format!("BullQueue_{name}"))
        .unwrap_or_else(|| "BullQueue_default".to_string())
}
