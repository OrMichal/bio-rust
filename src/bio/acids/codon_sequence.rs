use crate::{bio::acids::{AminoAcid, Codon}, prelude::Rna};

#[allow(dead_code)]
pub struct CodonSequence(Vec<Codon>);

impl CodonSequence {
    pub fn from_rna(rna: &Rna) -> Result<Self, &'static str> {
        let seq = rna.as_str();

        if seq.len() % 3 != 0 {
            return Err("RNA length must be devisible by 3")
        }

        let mut codons = Vec::new();

        for i in (0..seq.len()).step_by(3) {
            codons.push(Codon::new(&seq[i..i + 3])?);
        }

        Ok(Self(codons))
    }

    pub fn get(&self) -> &Vec<Codon> {
        &self.0
    }

    pub fn translate(&self) -> Vec<AminoAcid> {
        let mut aminos = Vec::new();

        for codon in &self.0 {
            let aa = codon.to_amino_acid();

            if matches!(aa, AminoAcid::Stop) {
                break;
            }

            aminos.push(aa);
        }

        aminos
    }
}
