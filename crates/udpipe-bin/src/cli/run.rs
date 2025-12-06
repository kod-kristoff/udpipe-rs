use crate::cli::flags;

impl flags::Run {
    pub fn run(self) -> anyhow::Result<()> {
        anyhow::bail!("'run' is not implemented");
    }
}
