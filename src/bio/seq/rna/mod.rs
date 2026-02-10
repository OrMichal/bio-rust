mod m_rna;

pub use m_rna::*;


#[allow(dead_code)]
pub enum RnaKind {
    Messanger,
    Transfer,
    Ribosomal,
    SmallNuclear,
    SmallNucleolar,
    Micro,
    LongNonCoding
}
