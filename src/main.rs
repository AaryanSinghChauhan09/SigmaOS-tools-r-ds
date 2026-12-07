//! SigmaOS-tools-r-ds — numeric CSV → DataFrame statistics CLI.
//!
//! Commands:
//!   stats <file.csv>     build a DataFrame from a numeric CSV
//!                        (header row + f64 cells) and print
//!                        per-column sum/mean plus shape
//!   cols <file.csv>      column names only

use std::process::ExitCode;
use tools_r_ds::DataFrame;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: r-ds stats|cols <file.csv>");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "cols" => {
            let text = match std::fs::read_to_string(&args[1]) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Some(h) = text.lines().next() {
                for (i, c) in h.split(',').enumerate() {
                    println!("col{i}: {}", c.trim().trim_matches('"'));
                }
            }
            ExitCode::SUCCESS
        }
        "stats" => {
            let text = match std::fs::read_to_string(&args[1]) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut lines = text.lines().filter(|l| !l.trim().is_empty());
            let Some(header_line) = lines.next() else {
                eprintln!("error: empty file");
                return ExitCode::FAILURE;
            };
            let header: Vec<String> = header_line
                .split(',')
                .map(|c| c.trim().trim_matches('"').to_string())
                .collect();
            let mut df = DataFrame::new();
            let mut col_data: Vec<Vec<f64>> = vec![Vec::new(); header.len()];
            let mut nrow = 0usize;
            for (i, line) in lines.enumerate() {
                let cells: Vec<&str> = line.split(',').collect();
                if cells.len() != header.len() {
                    eprintln!(
                        "row {}: expected {} cells, got {}",
                        i + 2,
                        header.len(),
                        cells.len()
                    );
                    return ExitCode::FAILURE;
                }
                for (j, c) in cells.iter().enumerate() {
                    match c.trim().trim_matches('"').parse::<f64>() {
                        Ok(v) => col_data[j].push(v),
                        Err(_) => {
                            eprintln!("row {} col {}: not numeric: {c:?}", i + 2, j + 1);
                            return ExitCode::FAILURE;
                        }
                    }
                }
                nrow += 1;
            }
            for (name, vals) in header.iter().zip(col_data) {
                if let Err(e) = df.add_column(name, vals) {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            }
            println!("nrow={nrow} ncol={}", df.ncol());
            let mut names: Vec<&String> = df.columns.keys().collect();
            names.sort();
            for name in names {
                println!(
                    "{name}: sum={:?} mean={:?}",
                    df.col_sum(name),
                    df.col_mean(name)
                );
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
