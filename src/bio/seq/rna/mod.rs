mod t_rna;
mod r_rna;
mod m_rna;

pub use m_rna::*;
pub use t_rna::*;
pub use r_rna::*;

#[allow(dead_code)]
pub enum Rna {
    MRna(),
    TRna(),
    RRna(),
    NcRna()
}
