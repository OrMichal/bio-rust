use std::str::FromStr;

use crate::{bio::acids::{Nucleotide, NucleotideSequence}, prelude::{Rna, RnaKind, capabilities::Transcribe}};

#[allow(dead_code)]
pub struct Dna(NucleotideSequence);

#[allow(dead_code)]
impl Dna {
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        if input.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'T')) {
            Ok(
                Self(NucleotideSequence::new(input)?)
            )
        } else {
            Err("Invalid DNA sequence")
        }
    }

    pub fn as_str(&self) -> String {
        self.0.as_str()
    }
}

#[allow(dead_code)]
impl Transcribe for Dna {
    fn transcribe(&self) -> Rna {
        Rna::from_nc(RnaKind::Messanger,
        self.0.get()
            .iter()
            .map(|n| n.rna_transcribe())
            .collect::<Vec<Nucleotide>>()
        )
    }
}

#[allow(dead_code)]
impl FromStr for Dna {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Dna::parse(s)
    }
}
