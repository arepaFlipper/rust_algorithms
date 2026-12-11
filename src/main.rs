use cli_table::{format::Justify, print_stdout, Cell, Style, Table};
use colored::*;
use std::io::{self, Write};
use std::{
    collections::BTreeMap,
    error::Error,
    process::{Command, Output},
};

pub mod exercises;

fn main() -> Result<(), Box<dyn Error>> {
    let exercises = BTreeMap::from([
        (1, "sum_all_numbers_in_range"),
        (2, "diff_two_arrays"),
        (3, "seek_and_destroy"),
        (4, "wherefore_art_thou"),
        (5, "spinal_tab_case"),
        (6, "pig_latin"),
        (7, "search_and_replace"),
        (8, "dna_pairing"),
        (9, "missing_letters"),
        (10, "sorted_union"),
        (11, "convert_html_entities"),
        (12, "sum_odd_fibonacci_numbers"),
        (13, "sum_all_primes"),
        (14, "smallest_common_multiple"),
        (15, "drop_it"),
        (16, "steamroller"),
        (17, "binary_agents"),
        (18, "everything_be_true"),
        (19, "arguments_optional"),
        (20, "make_a_person"),
        (21, "map_the_debris"),
    ]);

    println!(
        "{}\n{}\n{}",
        "========================================================="
            .bold()
            .yellow(),
        "WELCOME TO THE RUST ALGORITHMS AND DATA STRUCTURES COURSE"
            .bold()
            .yellow(),
        "========================================================="
            .bold()
            .yellow(),
    );

    let mut table = vec![];

    for (k, v) in &exercises {
        table.push(vec![k.cell().justify(Justify::Right), v.cell()]);
    }

    print_stdout(
        table
            .table()
            .title(vec!["No".cell().bold(true), "Exercise".cell().bold(true)])
            .bold(true),
    )?;

    loop {
        let mut exc = String::new();

        print!(
            "===> {} ({}): ",
            "Enter number of exercise".bold(),
            "To quit type 0".yellow()
        );
        io::stdout().flush()?;
        io::stdin().read_line(&mut exc)?;

        if exc.trim() == "all".to_string() {
            let output = Command::new("cargo").arg("test").output()?;

            report(&output);
            continue;
        }

        let exc = match exc.trim().parse() {
            Ok(e) => {
                if e >= 0 && e <= exercises.len() as i32 {
                    e
                } else {
                    -1
                }
            }
            Err(_) => -1,
        };

        if exc == 0 {
            break;
        } else if exc == -1 {
            println!(
                "{}",
                "Please enter the number of the exercise (1 - 21)"
                    .bold()
                    .red()
            );
            continue;
        }

        let output = Command::new("cargo")
            .arg("test")
            .arg("--")
            .arg(exercises.get(&exc).expect("Exercise not found"))
            .output()?;

        report(&output);
    }

    Ok(())
}

/// Prints the output of `cargo test` with colors and emojis:
/// ✅ in green for passing tests, ❌ in red for failing ones.
fn report(output: &Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut saw_result = false;

    for line in stdout.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("test ") && line.ends_with(" ... ok") {
            println!("✅ {}", line.green());
        } else if trimmed.starts_with("test ") && line.ends_with(" ... FAILED") {
            println!("❌ {}", line.red());
        } else if trimmed.starts_with("test result: ok.") {
            saw_result = true;
            println!("✅ {}", line.green().bold());
        } else if trimmed.starts_with("test result: FAILED.") {
            saw_result = true;
            println!("❌ {}", line.red().bold());
        } else {
            println!("{}", line);
        }
    }

    // A compile error produces no test results: show the compiler output.
    if !output.status.success() && !saw_result {
        let stderr = String::from_utf8_lossy(&output.stderr);
        println!("{}", stderr.red());
    }

    if output.status.success() {
        println!("{}", "✅ All tests passed!".green().bold());
    } else {
        println!("{}", "❌ Some tests failed.".red().bold());
    }
}
