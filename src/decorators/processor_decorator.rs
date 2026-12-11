#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Scope {
    DEFAULT,
    REQUEST,
    TRANSIENT,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProcessorOptions {
    pub name: Option<String>,
    pub scope: Option<Scope>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessorMetadata {
    pub options: ProcessorOptions,
}

pub trait IntoProcessorOptions {
    fn into_processor_options(self) -> ProcessorOptions;
}

impl IntoProcessorOptions for () {
    fn into_processor_options(self) -> ProcessorOptions {
        ProcessorOptions::default()
    }
}

impl IntoProcessorOptions for &str {
    fn into_processor_options(self) -> ProcessorOptions {
        ProcessorOptions {
            name: Some(self.to_string()),
            scope: None,
        }
    }
}

impl IntoProcessorOptions for String {
    fn into_processor_options(self) -> ProcessorOptions {
        ProcessorOptions {
            name: Some(self),
            scope: None,
        }
    }
}

impl IntoProcessorOptions for ProcessorOptions {
    fn into_processor_options(self) -> ProcessorOptions {
        self
    }
}

pub fn Processor(input: impl IntoProcessorOptions) -> ProcessorMetadata {
    ProcessorMetadata {
        options: input.into_processor_options(),
    }
}
