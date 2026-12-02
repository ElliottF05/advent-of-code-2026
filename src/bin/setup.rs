use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{self, Write as _},
    path::Path,
};

use anyhow::Context;
use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    year: usize,
    #[arg(long, default_value_t = 12)]
    num_days: usize,
    #[arg(long)]
    repo_url: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    // create `days/` directory
    fs::create_dir_all(root.join("src/days")).context("failed to create `days/` directory")?;

    // create each individual `dayX.rs`
    for day in 1..=args.num_days {
        let path = root.join(format!("src/days/day{day}.rs"));
        let day_rs = format!(
            r#"use crate::day::Day;

pub struct Day{day};

impl Day for Day{day} {{
    fn solve_part1(&self, input: &[u8]) -> String {{
        // write your code for part 1 here!
        let _ = input;
        "unimplemented".to_string()
    }}

    fn solve_part2(&self, input: &[u8]) -> String {{
        // write your code for part 2 here!
        let _ = input;
        "unimplemented".to_string()
    }}
}}
"#
        );
        match File::create_new(&path) {
            Ok(mut file) => file
                .write_all(day_rs.as_bytes())
                .with_context(|| format!("failed to write day{day}.rs"))?,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                eprintln!("skipping day{day}.rs (already exists)");
            },
            Err(e) => Err(e).with_context(|| format!("failed to create `day{day}.rs`"))?,
        }
    }

    // create `days/mod.rs`
    let mut mod_rs = String::new();
    writeln!(mod_rs, "use crate::day::Day;")?;
    writeln!(mod_rs)?;
    for day in 1..=args.num_days {
        writeln!(mod_rs, "mod day{day};")?;
    }
    writeln!(mod_rs)?;
    writeln!(mod_rs, "pub const DAYS: &[&dyn Day] = &[")?;
    for day in 1..=args.num_days {
        writeln!(mod_rs, "    &day{day}::Day{day},")?;
    }
    writeln!(mod_rs, "];")?;
    fs::write(root.join("src/days/mod.rs"), mod_rs).context("failed to write `mod.rs`")?;

    // create `config.rs`
    let config_rs = format!(
        r#"use dotenvy_macro::dotenv;

pub const EMAIL: &str = dotenv!("EMAIL");
// this comes from the session cookie on `adventofcode.com`
pub const SESSION: &str = dotenv!("SESSION");
pub const YEAR: usize = {};
pub const REPO_URL: &str = {:?};
"#,
        args.year, args.repo_url
    );
    fs::write(root.join("src/config.rs"), config_rs).context("failed to write `config.rs`")?;

    println!("successfully set up the repo for: {args:?}");
    Ok(())
}
