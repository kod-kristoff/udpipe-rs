use std::io;

use crate::sentence::{
    output_format::conllu_output_format::ConlluOutputFormat, sentence::Sentence,
};

mod conllu_output_format;

pub trait OutputFormat {
    fn write_sentence(&self, s: &Sentence, os: &mut dyn io::Write);
    fn finish_document(&self, os: &mut dyn io::Write) {}
}

pub fn new_conllu_output_format() -> Box<dyn OutputFormat> {
    let version = 2;
    Box::new(ConlluOutputFormat::new(version))
}
