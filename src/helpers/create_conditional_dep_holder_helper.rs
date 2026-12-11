use crate::errors::MissingBullSharedConfigurationError;

pub trait IConditionalDepHolder<T> {
    fn getDependencyRef(
        &self,
        caller: &str,
    ) -> Result<Option<&T>, MissingBullSharedConfigurationError>;
}

#[derive(Clone, Debug)]
pub struct ConditionalDepHolder<T> {
    pub depToken: String,
    pub optionalDep: String,
    pub dependencyRef: Option<T>,
}

impl<T> IConditionalDepHolder<T> for ConditionalDepHolder<T> {
    fn getDependencyRef(
        &self,
        caller: &str,
    ) -> Result<Option<&T>, MissingBullSharedConfigurationError> {
        if self.depToken != self.optionalDep && self.dependencyRef.is_none() {
            return Err(MissingBullSharedConfigurationError::new(
                self.depToken.clone(),
                caller.to_string(),
            ));
        }
        Ok(self.dependencyRef.as_ref())
    }
}

pub fn createConditionalDepHolder<T>(
    depToken: impl Into<String>,
    optionalDep: impl Into<String>,
    dependencyRef: Option<T>,
) -> ConditionalDepHolder<T> {
    ConditionalDepHolder {
        depToken: depToken.into(),
        optionalDep: optionalDep.into(),
        dependencyRef,
    }
}
