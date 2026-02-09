use std::ops::Range;

use crate::{bio::acids::NucleicAcid, prelude::capabilities::Translate};

#[allow(dead_code)]
#[derive(Debug, Clone)]
///struct representing an mRNA sequence
pub struct MRna {
    ///transcript id intended for FASTA headers, RNA-seq reading mapping, GTF/GFF annotation
    ///connection
    pub id: String,
    pub description: Option<String>,
    ///raw mRNA sequence string
    pub sequence: String,
    ///5' UTR (untranslated region) section of mRNA sequence before CDS (if exists)
    utr5: Option<Range<usize>>,
    ///coding sequence of mRNA used for protein translation
    cds: Range<usize>,
    ///3' UTR (untranslated region) section of mRNA sequence after CDS (if exists)
    utr3: Option<Range<usize>>,
    ///determines if the mRNA is eucariotic and has a 5' cap
    has_5_cap: bool,
    ///range of poly A tail at the end of an mRNA sequence
    poly_a_tail: Option<Range<usize>>,
    ///id of gene of type GTF/GFF intended for RNA-seq aggregation and differential expression
    pub gene_id: Option<String>,
    ///specific transcript id used for alternative splicing
    pub transcript_id: Option<String>
}

impl MRna {
    pub fn new(
        id: String,
        desc: Option<String>,
        sequence: String,
        utr5: Option<Range<usize>>,
        cds: Range<usize>,
        utr3: Option<Range<usize>>,
        has_5_cap: bool,
        poly_a_tail: Option<Range<usize>>,
        gene_id: Option<String>,
        transcript_id: Option<String>
    ) -> Result<Self, &'static str> {
        let _cds = &sequence[cds.clone()];

        if _cds.len() % 3 != 0 {
            Err("CDS length must be devisible by 3".into())
        } else if !_cds.starts_with("AUG") {
            Err("Missing start codon (AUG)".into())
        } else {
            Ok(Self { id, description: desc, sequence, utr5, cds, utr3, has_5_cap, poly_a_tail, gene_id, transcript_id })
        }
    }

    ///returns a CDS (coding sequence) part of the mRNA sequence
    pub fn cds_sequence(&self) -> &str {
        &self.sequence[self.cds.clone()]
    }

    ///returns the 5' UTR part of the mRNA sequence
    pub fn utr5_sequence(&self) -> Option<&str> {
        match &self.utr5 {
            Some(u) => Some(&self.sequence[u.clone()]),
            None => None
        }
    }

    ///returns the 3' UTR part of the mRNA sequence
    pub fn utr3_sequence(&self) -> Option<&str> {
        match &self.utr3 {
            Some(u) => Some(&self.sequence[u.clone()]),
            None => None
        }
    }

    ///returns the poly A tail part of the mRNA sequence
    pub fn poly_a_tail_sequence(&self) -> Option<&str> {
        match &self.poly_a_tail {
            Some(p) => Some(&self.sequence[p.clone()]),
            None => None
        }
    }
}

impl Translate for MRna {
    ///translates mRNA into a protein
    fn translate(&self) -> crate::prelude::Protein {
        todo!()
    }
}

impl NucleicAcid for MRna {
    ///returns a raw mRNA sequence
    fn sequence(&self) -> &str {
       &self.sequence 
    }
}
