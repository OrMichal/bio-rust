use std::str::FromStr;
use crate::prelude::*;

#[allow(dead_code)]
pub struct Dna(String);

#[allow(dead_code)]
impl Dna {
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        if input.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'T')) {
            Ok(Dna(input.to_string()))
        } else {
            Err("Invalid DNA sequence")
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[allow(dead_code)]
impl FromStr for Dna {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Dna::parse(s)
    }
}
