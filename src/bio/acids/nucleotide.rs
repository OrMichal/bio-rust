#[derive(Copy, Clone, Debug)]
pub enum Nucleotide {
    A,
    C,
    G,
    T,
    U
}

impl Nucleotide {
    pub fn from_char(input: char) -> Result<Self, &'static str> {
        match input {
            'A' => Ok(Nucleotide::A),
            'C' => Ok(Nucleotide::C),
            'G' => Ok(Nucleotide::G),
            'T' => Ok(Nucleotide::T),
            'U' => Ok(Nucleotide::U),
            _ => Err("invalid character passed into nucleotide")
        }
    }

    pub fn as_char(&self) -> char {
        match self {
            Self::A => 'A',
            Self::C => 'C',
            Self::G => 'G',
            Self::T => 'T',
            Self::U => 'U'
        }
    }

    pub fn rna_transcribe(self) -> Self {
        match self {
            Self::T => Self::A,
            Self::A => Self::U,
            Self::C => Self::G,
            Self::G => Self::C,
            Self::U => Self::U
        }
    }
}
