use unicode_properties::UnicodeGeneralCategory;

use crate::sentence::{sentence::Sentence, token::Token};

pub struct Detokenizer {
    data_lowercased: String,
    data_categorized: String,
    sa_lowercased: SuffixArray,
    sa_categorized: SuffixArray,
}

struct SuffixArray {}

impl Detokenizer {
    pub fn new(plain_text: &str) -> Self {
        let data_lowercased = plain_text.to_lowercase();
        let data_categorized = perform_categorize(plain_text);
        let sa_lowercased = SuffixArray::new(&data_lowercased);
        let sa_categorized = SuffixArray::new(&data_categorized);
        Self {
            data_lowercased,
            data_categorized,
            sa_lowercased,
            sa_categorized,
        }
    }

    pub fn detokenize(&self, s: &mut Sentence) {
        let mut previous_tok: Option<usize> = None;
        let mut i = 1;
        let mut j = 0;
        let num_words = s.num_words();
        while i < num_words {
            
            i +=1;
        }
        todo!()
    }
}

fn perform_categorize(input: &str) -> String {
    use unicode_properties::GeneralCategory::*;
    let mut output = String::with_capacity(input.len());
    for chr in input.chars() {
        match chr.general_category() {
           
            Control => output.push('C'),
            UppercaseLetter => output.push('L'),
NonspacingMark => output.push('M'),
DecimalNumber => output.push('N'),
ConnectorPunctuation => output.push('c'),
DashPunctuation => output.push('d'),
OpenPunctuation => output.push('s'),
ClosePunctuation => output.push('e'),
InitialPunctuation => output.push('i'),
            if (category & unicode::C) output.push_back('C');
    if (category & unicode::L) output.push_back('L');
    if (category & unicode::M) output.push_back('M');
    if (category & unicode::N) output.push_back('N');
    if (category & unicode::Pf) output.push_back('f');
    if (category & unicode::Po) output.push_back('o');
    if (category & unicode::S) output.push_back('S');
    if (category & unicode::Zl) output.push_back('Z');
    if (category & unicode::Zp) output.push_back('z');
    if (category & unicode::Zs) output.push_back(' ')
        }
    }
    todo!()
}

impl SuffixArray {
    pub fn new() -> Self {
        todo!()
    }
}
