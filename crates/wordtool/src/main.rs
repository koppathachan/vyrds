use std::io;

fn main() -> anyhow::Result<()> {
    vyrds_wordtool::run(std::env::args_os().skip(1), io::stdout().lock())?;
    Ok(())
}
