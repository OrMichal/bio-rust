use crate::bio::acids::Nucleotide;

pub struct NucleotideSequence(Vec<Nucleotide>);

impl NucleotideSequence {
    pub fn new(input: &str) -> Result<Self, &'static str> {
        if input.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'T' | 'U')) {
            Ok(Self(
                    input.chars()
                    .into_iter()
                    .map(|c| Nucleotide::from_char(c).unwrap())
                    .collect::<Vec<Nucleotide>>()
            ))
        } else {
            Err("Invalid Nucleotide sequence")
        }
    }

    pub fn from_vec(input: Vec<Nucleotide>) -> Self {
        Self(input)
    }

    pub fn as_str(&self) -> String {
        self.0
            .iter()
            .map(|n| n.as_char())
            .collect::<String>()
    }

    pub fn get(&self) -> &Vec<Nucleotide> {
        &self.0
    }
}
