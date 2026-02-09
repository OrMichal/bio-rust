#[allow(unused_imports)]
use crate::prelude::*;

#[test]
pub fn valid_mrna_transcription() {
    let dna = Dna::parse("ATTTG");

    let rna = match dna {
        Ok(d) => d.transcribe(),
        Err(e) => panic!("{e}")
    };

}

#[test]
#[should_panic]
pub fn invalid_rna_transcription() {
    let dna = Dna::parse("AG");

    let rna = match dna {
        Ok(d) => d.transcribe(),
        Err(e) => panic!("{e}")
    };

}
