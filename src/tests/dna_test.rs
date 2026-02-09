#[allow(unused_imports)]
use crate::prelude::*;

#[test]
fn valid_dna_parse() {
    let dna = Dna::parse("ACCCCGGGTT");

    assert!(dna.is_ok());
}

#[test]
fn invalid_dna_parse() {
    let dna = Dna::parse("alkdfjklajfklajfklja");

    assert!(dna.is_err());
}
