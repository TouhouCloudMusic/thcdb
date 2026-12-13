use std::fmt::Display;

use libfp::Len;

use crate::error::MessageError;

#[derive(Debug)]
pub struct ValidationError<T = MessageError>
where
    T: std::error::Error + 'static,
{
    source: T,
    additional: Vec<T>,
}

impl<T: std::error::Error + 'static> ValidationError<T> {
    pub fn reasons(&self) -> impl Iterator<Item = &T> {
        std::iter::once(&self.source).chain(&self.additional)
    }
}

impl<T: std::error::Error + 'static> Display for ValidationError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.source, f)?;
        for reason in &self.additional {
            write!(f, "\n{reason}")?;
        }
        Ok(())
    }
}

impl<T: std::error::Error + 'static> std::error::Error for ValidationError<T> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.source()
    }
}

impl<T> From<T> for ValidationError<T>
where
    T: std::error::Error + 'static,
{
    fn from(source: T) -> Self {
        Self {
            source,
            additional: Vec::new(),
        }
    }
}

impl ValidationError {
    pub fn new(message: impl Into<String>) -> Self {
        MessageError::new(message).into()
    }

    pub fn from_reasons(reasons: Vec<String>) -> Result<(), Self> {
        let mut reasons = reasons.into_iter().map(MessageError::new);
        let Some(source) = reasons.next() else {
            return Ok(());
        };
        Err(Self {
            source,
            additional: reasons.collect(),
        })
    }
}

pub struct InvalidLen<T: Len> {
    received: T::Unit,
}

impl<T> Display for InvalidLen<T>
where
    T: LenCheck,
    T::Unit: Display + PartialOrd,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Invalid len, received: {}, min: {}, max: {}",
            self.received,
            T::MIN,
            T::MAX
        )
    }
}

pub trait LenCheck: Len
where
    Self: Sized,
    Self::Unit: PartialOrd,
{
    const MAX: Self::Unit;
    const MIN: Self::Unit;

    fn len_check(self) -> Result<Self, InvalidLen<Self>> {
        let len = self.len();
        if Self::MIN <= len && len <= Self::MAX {
            Ok(self)
        } else {
            Err(InvalidLen { received: len })
        }
    }
}
