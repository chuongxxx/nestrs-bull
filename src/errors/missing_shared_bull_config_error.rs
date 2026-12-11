use thiserror::Error;

#[derive(Debug, Error, Clone, Eq, PartialEq)]
#[error(
    "Configuration \"{configKey}\" referenced from the \"Queue({queueName})\" options does not exist."
)]
pub struct MissingBullSharedConfigurationError {
    pub configKey: String,
    pub queueName: String,
}

impl MissingBullSharedConfigurationError {
    pub fn new(configKey: impl Into<String>, queueName: impl Into<String>) -> Self {
        Self {
            configKey: configKey.into(),
            queueName: queueName.into(),
        }
    }
}
