use crate::bio::acids::{Nucleotide, NucleotideSequence};
use crate::bio::seq::RnaKind;

#[allow(dead_code)]
pub struct Rna(NucleotideSequence, RnaKind);

impl Rna {
    pub fn parse(kind: RnaKind, input: &str) -> Result<Self, &'static str> {
        if input.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'U')) {
            Ok(
                Self(
                    NucleotideSequence::new(input)?,
                    kind
                )
            )
        } else {
            Err("Invalid RNA sequence")
        }
    }

    pub fn from_nc(kind: RnaKind, input: Vec<Nucleotide>) -> Self {
        Self(NucleotideSequence::from_vec(input), kind)
    }

    pub fn as_str(&self) -> String {
        self.0.as_str()
    }

    pub fn get_kind(&self) -> &RnaKind {
        &self.1
    }
}
