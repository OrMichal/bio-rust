#[allow(dead_code)]
pub trait NucleicAcid {
    fn sequence(&self) -> &str;
}
