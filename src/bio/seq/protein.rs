use crate::{bio::acids::{AminoAcid, CodonSequence}, prelude::{Rna, RnaKind}};

#[allow(dead_code)]
pub struct Protein(Vec<AminoAcid>);

#[allow(dead_code)]
impl Protein {
    pub fn from_rna(rna: &Rna) -> Result<Self, &'static str> {
        match rna.get_kind() {
            RnaKind::Messanger => {
                let seq = CodonSequence::from_rna(rna)?;
                Ok(Self(seq.translate()))
                
            },
            _ => Err("Protein can be translated only from mRNA"),
            
        }
    }

    pub fn to_string(&self) -> String {
        self.0.iter()
           .map(|aa| aa.to_string())
           .collect::<Vec<String>>()
           .join("-")
    }
}
