use crate::bio::acids::{AminoAcid, Nucleotide};

#[allow(dead_code)]
pub struct Codon([Nucleotide; 3]);

impl Codon {
    pub fn new(input: &str) -> Result<Self, &'static str> {
        if input.len() > 3 {
            Err("Condon cannot contain more than 3 nucleotides")
        } else {
            let mut chars = input.chars();

            Ok(
                Self(
                    [
                        Nucleotide::from_char(chars.next().unwrap())?,
                        Nucleotide::from_char(chars.next().unwrap())?,
                        Nucleotide::from_char(chars.next().unwrap())?,
                    ]
                )
            )
        }
    }

    pub fn get(&self) -> &[Nucleotide; 3] {
        &self.0
    }

    pub fn to_amino_acid(&self) -> AminoAcid {
        use AminoAcid::*;
        use Nucleotide::*;

        match self.0 {
            [A, U, G] => Methionine,
            [U, U, U] | [U, U, C] => Phenylalanine,
            [G, C, U] | [G, C, C] | [G, C, A] | [G, C, G] => Alanine,
            [U, A, A] | [U, A, G] | [U, G, A] => Stop,
            _ => Unknown
        }
    }
}
