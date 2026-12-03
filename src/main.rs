use std::{
    fs, io,
    path::Path,
    time::{Duration, Instant},
};

use anyhow::{Context, bail};
use aoc_utils::Day;
use clap::{Parser, Subcommand, ValueEnum};
use jiff::{SignedDuration, Timestamp, Unit, civil};

use crate::{
    config::{EMAIL, REPO_URL, SESSION, YEAR},
    days::DAYS,
};

mod config;
mod days;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    All,
    Part {
        day: usize,
        part: Part,
        #[arg(short, long)]
        test: bool,
    },
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
enum Part {
    #[value(name = "1")]
    One = 1,
    #[value(name = "2")]
    Two = 2,
}

fn get_input(day: usize) -> anyhow::Result<Vec<u8>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("inputs/day{day}.txt"));
    match fs::read(&path) {
        Ok(input) => Ok(input),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            eprintln!("fetching input for day {day}...");
            let input =
                fetch_input(day).with_context(|| format!("failed to fetch input for day {day}"))?;
            fs::write(&path, &input)
                .with_context(|| format!("failed to cache input at {path:?}"))?;
            Ok(input)
        },
        Err(e) => Err(e).with_context(|| format!("failed to read {path:?}")),
    }
}

fn fetch_input(day: usize) -> Result<Vec<u8>, ureq::Error> {
    ureq::get(&format!("https://adventofcode.com/{YEAR}/day/{day}/input"))
        .header("Cookie", &format!("session={SESSION}"))
        .header("User-Agent", &format!("{REPO_URL} by {EMAIL}"))
        .call()?
        .into_body()
        .read_to_vec()
}

fn time_until_unlock(day: usize, now: Timestamp) -> Option<SignedDuration> {
    let unlock = civil::date(YEAR as i16, 12, day as i8)
        .at(0, 0, 0, 0)
        .in_tz("America/New_York")
        .expect("unlock time is valid")
        .timestamp();
    (now < unlock).then(|| {
        now.duration_until(unlock).round(Unit::Second).expect("rounding to seconds is valid")
    })
}

fn run_part(day: &dyn Day, d: usize, part: Part, input: &[u8]) -> Duration {
    let start = Instant::now();
    let result = match part {
        Part::One => day.solve_part1(input),
        Part::Two => day.solve_part2(input),
    };
    let duration = start.elapsed();
    println!("day {} part {}: {} ({:.2?})", d, part as usize, result, duration);
    duration
}

fn main() -> anyhow::Result<()> {
    let now = Timestamp::now();
    match Cli::parse().command {
        Commands::All => {
            let mut total_duration = Duration::ZERO;
            for (i, day) in DAYS.iter().enumerate() {
                let d = i + 1;
                if let Some(remaining) = time_until_unlock(d, now) {
                    eprintln!(
                        "day {d} isn't unlocked yet (unlocks in {remaining:#}), stopping here..."
                    );
                    break;
                }
                let input = get_input(d)?;
                for part in [Part::One, Part::Two] {
                    total_duration += run_part(*day, d, part, &input);
                }
            }
            println!("total: {:.2?}", total_duration);
        },
        Commands::Part { day: d, part, test } => {
            let day = d
                .checked_sub(1)
                .and_then(|i| DAYS.get(i))
                .with_context(|| format!("day {d} doesn't exist (1..={})", DAYS.len()))?;
            let input = if test {
                let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/test.txt");
                fs::read(&path).with_context(|| format!("failed to read {path:?}"))
            } else {
                if let Some(remaining) = time_until_unlock(d, now) {
                    bail!("day {d} isn't unlocked yet (unlocks in {remaining:#})");
                }
                get_input(d)
            }?;
            run_part(*day, d, part, &input);
        },
    }
    Ok(())
}
