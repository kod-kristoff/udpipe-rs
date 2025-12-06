use crate::cli::flags;

impl flags::Train {
    pub fn run(self) -> anyhow::Result<()> {
        anyhow::bail!("'train' is not implemented");
    }
}
