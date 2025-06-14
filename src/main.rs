mod app;
mod crossterm;
mod pgutils;
mod ui;
use crate::crossterm::run;
use clap::Parser;
use std::{error::Error, time::Duration};

/// Pgtop commandline args
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    /// time in ms between two ticks.
    #[clap(long, default_value_t = 250)]
    tick_rate: u64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let tick_rate = Duration::from_millis(cli.tick_rate);
    let seconds = tick_rate.as_secs();
    println!("Ther are {} seconds to go", seconds);
    run(tick_rate)?;
    Ok(())
}
