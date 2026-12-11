pub const BULL_CONFIG_DEFAULT_TOKEN: &str = "BULL_CONFIG(default)";

pub fn getSharedConfigToken(configKey: Option<&str>) -> String {
    configKey
        .filter(|key| !key.is_empty())
        .map(|key| format!("BULL_CONFIG({key})"))
        .unwrap_or_else(|| BULL_CONFIG_DEFAULT_TOKEN.to_string())
}
