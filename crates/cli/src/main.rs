use std::io;

fn main() -> anyhow::Result<()> {
    vyrds_cli::run(
        std::env::args_os().skip(1),
        io::stdin().lock(),
        io::stdout().lock(),
    )?;
    Ok(())
}
