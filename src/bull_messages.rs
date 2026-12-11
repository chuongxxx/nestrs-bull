pub fn NO_QUEUE_FOUND(name: Option<&str>) -> String {
    name.filter(|name| !name.is_empty())
        .map(|name| {
            format!("No Queue was found with the given name ({name}). Check your configuration.")
        })
        .unwrap_or_else(|| "No Queue was found. Check your configuration.".to_string())
}
