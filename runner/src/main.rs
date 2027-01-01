use std::path::{Path, PathBuf};
use std::process::ExitCode;

use aoc_2025::AOCYear2025;
use aoc_2026::AOCYear2026;
use aoc_lib::year::AOCYear;
use clap::{Parser, Subcommand};
use ureq::Agent;

#[derive(Parser)]
#[command(name = "aoc", about = "Advent of Code runner")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Run {
        #[arg(short, long)]
        year: u32,

        #[arg(short, long)]
        day: Option<u8>,
    },

    Download {
        #[arg(short, long)]
        year: u32,

        #[arg(short, long)]
        session: String,
    },
}

#[expect(
    clippy::print_stderr,
    reason = "CLI binary reports top-level errors to stderr"
)]
fn main() -> ExitCode {
    let args = Cli::parse();
    let result = match args.command {
        Command::Run { year, day } => run(year, day),
        Command::Download { year, session } => download(year, &session),
    };

    if let Err(err) = result {
        eprintln!("Error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn get_year(year: u32) -> Result<&'static dyn AOCYear, String> {
    match year {
        2025 => Ok(&AOCYear2025),
        2026 => Ok(&AOCYear2026),
        y => Err(format!("Year {y} is not implemented")),
    }
}

fn run(year: u32, day: Option<u8>) -> Result<(), String> {
    let aoc_year = get_year(year)?;

    if let Some(day) = day {
        if day == 0 || day > aoc_year.num_days() {
            return Err(format!(
                "Day {day} is out of range for year {year} (valid: 1..={})",
                aoc_year.num_days()
            ));
        }
        let input = read_input(year, day)?;
        aoc_year.run_day(day, &input);
    } else {
        for day in 1..=aoc_year.num_days() {
            let input = read_input(year, day)?;
            aoc_year.run_day(day, &input);
        }
    }
    Ok(())
}

fn read_input(year: u32, day: u8) -> Result<String, String> {
    let path = input_path(year, day);
    let mut input = std::fs::read_to_string(&path)
        .map_err(|e| format!("Could not read input file '{}': {e}", path.display()))?;
    let trimmed_len = input.trim_end_matches('\n').len();
    input.truncate(trimmed_len);
    Ok(input)
}

#[expect(
    clippy::print_stderr,
    reason = "CLI reports per-day download failures to stderr while continuing"
)]
fn download(year: u32, session: &str) -> Result<(), String> {
    let num_days = get_year(year)?.num_days();

    let agent = Agent::new_with_defaults();
    std::fs::create_dir_all(input_dir(year))
        .map_err(|e| format!("Failed to create input directory: {e}"))?;

    for day in 1..=num_days {
        let path = input_path(year, day);
        if path.exists() {
            println!("Day {day:02}: already exists, skipping");
            continue;
        }
        if let Err(err) = download_day(&agent, session, year, day, &path) {
            eprintln!("{err}");
        }
    }
    Ok(())
}

fn download_day(
    agent: &Agent,
    session: &str,
    year: u32,
    day: u8,
    path: &Path,
) -> Result<(), String> {
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let mut response = agent
        .get(&url)
        .header("Cookie", format!("session={session}"))
        .header(
            "User-Agent",
            "https://github.com/Priyansh6/aoc-rust by @Priyansh6",
        )
        .call()
        .map_err(|e| format!("Day {day:02}: request error — {e}"))?;

    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Day {day:02}: failed to read response body: {e}"))?;
    std::fs::write(path, text)
        .map_err(|e| format!("Day {day:02}: failed to write input file: {e}"))?;
    println!("Day {day:02}: downloaded");
    Ok(())
}

fn input_dir(year: u32) -> PathBuf {
    PathBuf::from("inputs").join(year.to_string())
}

fn input_path(year: u32, day: u8) -> PathBuf {
    input_dir(year).join(format!("day{day:02}.txt"))
}
