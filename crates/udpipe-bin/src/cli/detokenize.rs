use std::io;
use std::path::Path;

use fs_err as fs;
use udpipe::sentence::input_format::new_conllu_input_format;
use udpipe::sentence::output_format::new_conllu_output_format;
use udpipe::sentence::sentence::Sentence;
use udpipe::tokenizer::detokenizer::Detokenizer;
use udpipe::utils::process_args::process_args_with_output_template;

use crate::cli::flags;

impl flags::Detokenize {
    pub fn run(self) -> anyhow::Result<()> {
        let Self {
            outfile,
            raw_text_file,
            input_files,
        } = self;
        let raw_text = fs::read_to_string(&raw_text_file)?;
        let mut detokenizer = Detokenizer::new(&raw_text);
        process_args_with_output_template(
            2,
            &input_files,
            &outfile,
            |is: &mut dyn io::BufRead,
             os: &mut dyn io::Write,
             is_name: &Path,
             output_template: &str|
             -> Result<(), anyhow::Error> {
                let mut block = String::new();
                {
                    let mut conllu_input = new_conllu_input_format();
                    let conllu_ouput = new_conllu_output_format();
                    let mut s = Sentence::default();
                    let mut error = String::new();
                    loop {
                        {
                            if !conllu_input.read_block(is, &mut block) {
                                break;
                            }
                        }
                        conllu_input.set_text(&block);
                        while conllu_input.next_sentence(&mut s, &mut error) {
                            detokenizer.detokenize(&mut s);
                            conllu_ouput.write_sentence(&s, os);
                        }
                        if !error.is_empty() {
                            anyhow::bail!("An error occurred during UDPipe execution: {}", error);
                        }
                    }

                    conllu_ouput.finish_document(os);
                }
                Ok(())
            },
        )?;
        Ok(())
        // anyhow::bail!("'detokenize' is not implemented");
    }
}
