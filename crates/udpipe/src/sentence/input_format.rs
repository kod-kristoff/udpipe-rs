use std::io;

use crate::sentence::{input_format::conllu_input_format::ConlluInputFormat, sentence::Sentence};

mod conllu_input_format;

pub trait InputFormat {
    fn read_block(&self, is: &mut dyn io::BufRead, block: &mut String) -> bool;
    fn reset_document(&mut self, id: &str);
    fn set_text(&mut self, text: &str) {
        self.set_text_make_copy(text, false)
    }
    fn set_text_make_copy(&mut self, text: &str, make_copy: bool);
    fn next_sentence(&mut self, s: &mut Sentence, error: &mut String) -> bool;
}

pub fn new_conllu_input_format() -> Box<dyn InputFormat> {
    let version = 2;
    Box::new(ConlluInputFormat::new(version))
}
