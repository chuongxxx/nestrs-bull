use crate::utils::getQueueToken;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InjectQueueMetadata {
    pub token: String,
}

impl InjectQueueMetadata {
    pub fn new(name: Option<&str>) -> Self {
        Self {
            token: getQueueToken(name),
        }
    }
}

#[allow(non_snake_case)]
pub fn InjectQueue(name: Option<&str>) -> InjectQueueMetadata {
    InjectQueueMetadata::new(name)
}
