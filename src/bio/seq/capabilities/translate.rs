use crate::prelude::Protein;

#[allow(dead_code)]
pub trait Translate {
    fn translate(&self) -> Protein;
}
