use crate::prelude::capabilities::Transcribe;
#[allow(unused_imports)]
use crate::prelude::*;

#[test]
pub fn valid_mrna_transcription() {
    let dna = Dna::parse("ATTTG");
    let rna = dna.expect("Invalid DNA");

    let rna = rna.transcribe();

    assert_eq!(rna.as_str(), "UAAAC".to_string());

}

#[test]
#[should_panic]
pub fn invalid_rna_transcription() {
    let dna = Dna::parse("ATTTGX");
    let rna = dna.expect("Invalid DNA");

    let rna = rna.transcribe();

    assert_eq!(rna.as_str(), "UAAAC".to_string());
}
