mod app;
mod crossterm;
mod pgutils;
mod ui;
use crate::crossterm::run;
use argh::FromArgs;
use std::{error::Error, time::Duration};

/// Pgtop commandline args
#[derive(Debug, FromArgs)]
struct Cli {
    /// time in ms between two ticks.
    #[argh(option, default = "250")]
    tick_rate: u64,
    /// whether unicode symbols are used to improve the overall look of the app
    #[argh(option, default = "true")]
    enhanced_graphics: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli: Cli = argh::from_env();
    let tick_rate = Duration::from_millis(cli.tick_rate);
    let seconds = tick_rate.as_secs();
    println!("Ther are {} seconds to go", seconds);
    run(tick_rate, cli.enhanced_graphics)?;
    Ok(())
}
