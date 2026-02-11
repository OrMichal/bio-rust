use crate::bio::acids::Codon;
use crate::prelude::acids::Nucleotide;

#[allow(dead_code)]
#[derive(Debug)]
pub enum AminoAcid {
    Methionine,
    Phenylalanine,
    Alanine,
    Stop,
    Unknown
}

impl AminoAcid {
    pub fn from_codon(codon: Codon) -> Self {
        use Nucleotide::*;
        match &codon.get() {
            [A, U, G] => Self::Methionine,
            [U, U, U] | [U, U, C] => Self::Phenylalanine,
            [G, C, U] | [G, C, C] | [G, C, A] | [G, C, G] => Self::Alanine,
            [U, A, A] | [U, A, G] | [U, G, A] => Self::Stop,
            _ => Self::Unknown
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Self::Methionine => "Met".to_string(),
            Self::Phenylalanine => "Phe".to_string(),
            Self::Alanine => "Ala".to_string(),
            Self::Stop => "Stop".to_string(),
            Self::Unknown => "???".to_string()
        }
    }
}
