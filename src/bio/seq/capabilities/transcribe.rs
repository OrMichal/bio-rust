use crate::prelude::Rna;

#[allow(dead_code)]
pub trait Transcribe {
    fn transcribe(&self) -> Rna;
}
