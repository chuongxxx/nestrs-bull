use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;
use thiserror::Error;

use crate::bull_messages::NO_QUEUE_FOUND;
use crate::bull_providers::BullQueue;
use crate::bull_types::BullQueueEventOptions;
use crate::utils::getQueueToken;

pub type BullExplorerEventHandler =
    Arc<dyn Fn(BullExplorerEventContext) -> Result<(), String> + Send + Sync + 'static>;

#[derive(Clone, Debug)]
pub struct BullExplorerEventContext {
    pub queueName: String,
    pub eventName: String,
    pub jobId: Option<String>,
    pub jobName: Option<String>,
    pub payload: Value,
}

#[derive(Clone, Debug)]
pub struct BullExplorer {
    queues: HashMap<String, BullQueue>,
    listeners: Vec<RegisteredListener>,
}

#[derive(Clone)]
struct RegisteredListener {
    queueName: String,
    options: BullQueueEventOptions,
    handler: BullExplorerEventHandler,
}

impl std::fmt::Debug for RegisteredListener {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegisteredListener")
            .field("queueName", &self.queueName)
            .field("options", &self.options)
            .field("handler", &"<handler>")
            .finish()
    }
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum BullExplorerError {
    #[error("{0}")]
    QueueNotFound(String),
    #[error("{0}")]
    Handler(String),
}

impl BullExplorer {
    pub fn new(queues: impl IntoIterator<Item = BullQueue>) -> Self {
        Self {
            queues: queues
                .into_iter()
                .map(|queue| (getQueueToken(Some(&queue.name)), queue))
                .collect(),
            listeners: Vec::new(),
        }
    }

    pub fn onModuleInit(&mut self) {
        self.explore();
    }

    pub fn explore(&mut self) {}

    pub fn getQueue(
        &self,
        queueToken: &str,
        queueName: Option<&str>,
    ) -> Result<&BullQueue, BullExplorerError> {
        self.queues
            .get(queueToken)
            .ok_or_else(|| BullExplorerError::QueueNotFound(NO_QUEUE_FOUND(queueName)))
    }

    pub fn handleProcessor(&mut self, _queue: &BullQueue) {}

    pub fn handleListener(
        &mut self,
        queueName: impl Into<String>,
        options: BullQueueEventOptions,
        handler: BullExplorerEventHandler,
    ) {
        self.listeners.push(RegisteredListener {
            queueName: queueName.into(),
            options,
            handler,
        });
    }

    pub fn emit(&self, context: BullExplorerEventContext) -> Result<(), BullExplorerError> {
        for listener in self.listeners.iter().filter(|listener| {
            listener.queueName == context.queueName
                && listener.options.eventName.as_str() == context.eventName
                && listener
                    .options
                    .name
                    .as_ref()
                    .map(|name| context.jobName.as_ref() == Some(name))
                    .unwrap_or(true)
                && listener
                    .options
                    .id
                    .as_ref()
                    .map(|id| context.jobId.as_ref() == Some(id))
                    .unwrap_or(true)
        }) {
            (listener.handler)(context.clone()).map_err(BullExplorerError::Handler)?;
        }
        Ok(())
    }
}
