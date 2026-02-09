use crate::prelude::RnaType;

#[allow(dead_code)]
pub trait Transcribe {
    fn transcribe(&self) -> RnaType;
}
