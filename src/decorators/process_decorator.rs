#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProcessOptions {
    pub name: Option<String>,
    pub concurrency: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessMetadata {
    pub options: ProcessOptions,
}

pub trait IntoProcessOptions {
    fn into_process_options(self) -> ProcessOptions;
}

impl IntoProcessOptions for () {
    fn into_process_options(self) -> ProcessOptions {
        ProcessOptions::default()
    }
}

impl IntoProcessOptions for &str {
    fn into_process_options(self) -> ProcessOptions {
        ProcessOptions {
            name: Some(self.to_string()),
            concurrency: None,
        }
    }
}

impl IntoProcessOptions for String {
    fn into_process_options(self) -> ProcessOptions {
        ProcessOptions {
            name: Some(self),
            concurrency: None,
        }
    }
}

impl IntoProcessOptions for ProcessOptions {
    fn into_process_options(self) -> ProcessOptions {
        self
    }
}

pub fn Process(input: impl IntoProcessOptions) -> ProcessMetadata {
    ProcessMetadata {
        options: input.into_process_options(),
    }
}
