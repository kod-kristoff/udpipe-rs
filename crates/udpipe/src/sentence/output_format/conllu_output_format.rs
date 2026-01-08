use crate::sentence::output_format::OutputFormat;

pub struct ConlluOutputFormat {}

impl ConlluOutputFormat {
    pub fn new(version: u8) -> Self {
        Self {}
    }
}

impl OutputFormat for ConlluOutputFormat {
    fn write_sentence(&self, s: &crate::sentence::sentence::Sentence, os: &mut dyn std::io::Write) {
        todo!()
    }
}
