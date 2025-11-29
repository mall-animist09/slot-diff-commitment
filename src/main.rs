// src/main.rs

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use clap::Parser;
use slot_diff_commitment::{commit_single, commit_batch};

/// Example CLI.
///
/// Usage:
///   slot-diff-commitment 12 34
///   slot-diff-commitment --batch slots.csv
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// First slot (single mode)
    slot_a: Option<u64>,

    /// Second slot (single mode)
    slot_b: Option<u64>,

    /// Batch mode: path to a file containing "slot_a,slot_b" per line.
    #[arg(long)]
    batch: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if let Some(path) = args.batch {
        // BATCH MODE
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut pairs: Vec<(u64, u64)> = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let parts: Vec<_> = line.split(',').collect();
            if parts.len() != 2 {
                anyhow::bail!("Invalid line (expected 'slot_a,slot_b'): {line}");
            }
            let a: u64 = parts[0].trim().parse()?;
            let b: u64 = parts[1].trim().parse()?;
            pairs.push((a, b));
        }

        let commitment = commit_batch(&pairs);
        println!("batch_commitment: 0x{}", hex::encode(commitment));
        return Ok(());
    }

    // SINGLE MODE
    let (slot_a, slot_b) = match (args.slot_a, args.slot_b) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            eprintln!("Either provide `slot_a slot_b` OR `--batch path.csv`");
            std::process::exit(1);
        }
    };

    let commitment = commit_single(slot_a, slot_b);
    println!("commitment: 0x{}", hex::encode(commitment));
    Ok(())
}
