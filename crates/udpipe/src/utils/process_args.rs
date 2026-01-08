use fs_err as fs;
use std::{
    io,
    path::{Path, PathBuf},
};

pub fn process_args_with_output_template<T>(
    argi: usize,
    argv: &[PathBuf],
    output_template: &str,
    mut processor: T,
) -> Result<(), anyhow::Error>
where
    T: FnMut(&mut dyn io::BufRead, &mut dyn io::Write, &Path, &str) -> Result<(), anyhow::Error>,
{
    let output_per_file = output_template.find("{}").is_some();
    if argv.is_empty() && output_per_file {
        return Err(anyhow::anyhow!(
            "Cannot use output template with {{}} when reading from standard input!"
        ));
    }
    let mut i = argi;
    let mut input_file_root = String::new();
    let mut output_file_name;
    let mut output_file: Box<dyn io::Write>;
    while i < argv.len() || i == argi {
        let mut input: Box<dyn io::BufRead> = if i < argv.len() {
            dbg!(&argv[i]);
            input_file_root = argv[i].file_stem().unwrap().to_string_lossy().into();
            Box::new(io::BufReader::new(fs::File::open(&argv[i])?))
        } else {
            Box::new(io::stdin().lock())
        };
        output_file = if !output_template.is_empty() && (i == argi || output_per_file) {
            output_file_name = output_template.replace("{}", &input_file_root);
            Box::new(fs::File::create(&output_file_name)?)
        } else {
            Box::new(io::stdout().lock())
        };
        processor(
            &mut input,
            &mut output_file,
            if i < argv.len() {
                &argv[i]
            } else {
                Path::new("")
            },
            output_template,
        )?;
        i += 1;
    }
    Ok(())
}
