use clap::Parser;
use color_eyre::eyre::Result;

mod app;
mod config;
mod tui;
mod ui;
mod users;

#[derive(Parser, Debug)]
#[command(
    name = "samba-tui",
    version,
    about = "A TUI for configuring Samba shares"
)]
struct Args {}

fn main() -> Result<()> {
    color_eyre::install()?;
    let _args = Args::parse();

    let mut tui = tui::Tui::new()?;
    tui.run()?;

    Ok(())
}
