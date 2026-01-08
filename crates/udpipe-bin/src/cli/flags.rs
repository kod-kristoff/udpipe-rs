use std::path::PathBuf;

#[derive(Debug, clap::Parser)]
pub struct Options {
    #[clap(subcommand)]
    pub command: Command,
}

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Run(Run),
    Train(Train),
    Detokenize(Detokenize),
}

#[derive(Debug, clap::Args)]
pub struct Run {
    /// measure accuracy only
    #[arg(long)]
    pub accuracy: bool,
    /// input format
    #[arg(long, conflicts_with = "accuracy")]
    pub input: Option<InputFormat>,
    /// process sentences immediately during loading
    #[arg(long)]
    pub immediate: bool,
    /// output file template
    #[arg(long)]
    pub outfile: Option<PathBuf>,
    /// output format
    #[arg(long, conflicts_with = "accuracy")]
    pub output: Option<OutputFormat>,
    /// perform tokenization
    #[arg(long)]
    pub tokenize: bool,
    /// tokenizer options, implies --tokenize
    #[arg(long)]
    pub tokenizer: Option<String>,
    /// perform tagging
    #[arg(long)]
    pub tag: bool,
    /// tagger options, implies --tag
    #[arg(long)]
    pub tagger: Option<String>,
    /// perform parsing
    #[arg(long)]
    pub parse: bool,
    /// parser options, implies --parse
    #[arg(long)]
    pub parser: Option<String>,
    pub model_file: PathBuf,
    pub input_files: Vec<PathBuf>,
}

#[derive(Debug, clap::Args)]
pub struct Train {
    /// which method to use
    #[arg(long, default_value = "morphodita_parsito")]
    pub method: String,
    /// tokenizer options
    #[arg(long)]
    pub tokenizer: Option<String>,
    /// tagger options
    #[arg(long)]
    pub tagger: Option<String>,
    /// parser options
    #[arg(long)]
    pub parser: Option<String>,
    pub model_file: PathBuf,
    pub input_files: Vec<PathBuf>,
}

#[derive(Debug, clap::Args)]
pub struct Detokenize {
    /// output file template
    #[arg(long, default_value = "")]
    pub outfile: String,
    pub raw_text_file: PathBuf,
    pub input_files: Vec<PathBuf>,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum InputFormat {
    Conllu,
    GenericTokenizer,
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum OutputFormat {
    Conllu,
    Epe,
    Matxin,
    Horizontal,
    Plaintext,
    Vertical,
}
