use crate::{bio::acids::CodonSequence, prelude::{Protein, Rna}};

#[test]
pub fn test_valid_protein() {
    let rna = Rna::parse(crate::prelude::RnaKind::Messanger, "AUGGCUUUUUAA").unwrap();
    let protein = Protein::from_rna(&rna).unwrap();

    assert_eq!(protein.to_string(), "Met-Ala-Phe".to_string())
}
