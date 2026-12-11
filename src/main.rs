use cli_table::{format::Justify, print_stdout, Cell, Style, Table};
use colored::*;
use std::io::{self, Write};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    path::Path,
    process::{Command, Output},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, SystemTime},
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

    // Read stdin on its own thread so the watch loop can wait for a key
    // press and for file changes at the same time.
    let input = spawn_stdin_reader();

    loop {
        print!(
            "===> {} ({}): ",
            "Enter number of exercise".bold(),
            "To quit type 0".yellow()
        );
        io::stdout().flush()?;
        let Ok(exc) = input.recv() else { break }; // stdin closed

        if exc.trim() == "all".to_string() {
            let output = Command::new("cargo")
                .args(["test", "--", "--show-output"])
                .output()?;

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

        let name = exercises.get(&exc).expect("Exercise not found");
        if !watch_exercise(name, &input)? {
            break; // stdin closed
        }
    }

    Ok(())
}

/// Sends every line typed on stdin through a channel.
fn spawn_stdin_reader() -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || loop {
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if tx.send(line).is_err() {
                    break;
                }
            }
        }
    });
    rx
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn run_exercise(name: &str) -> io::Result<()> {
    // --show-output prints the println! output of passing tests too
    // (failing tests always show it).
    let output = Command::new("cargo")
        .args(["test", "--", "--show-output", name])
        .output()?;
    report(&output);
    Ok(())
}

/// Runs the exercise's tests, then runs them again every time its file is
/// saved, until the user presses Enter. Returns false if stdin was closed.
fn watch_exercise(name: &str, input: &Receiver<String>) -> io::Result<bool> {
    let path = Path::new("src/exercises").join(format!("{name}.rs"));
    let mut last = modified(&path);

    let banner = || {
        println!(
            "{} {} ({})",
            "👀 Watching".cyan().bold(),
            path.display(),
            "press Enter to go back to the menu".yellow()
        );
    };

    run_exercise(name)?;
    banner();

    loop {
        match input.recv_timeout(Duration::from_millis(500)) {
            Ok(_) => return Ok(true),
            Err(RecvTimeoutError::Disconnected) => return Ok(false),
            Err(RecvTimeoutError::Timeout) => {}
        }

        let now = modified(&path);
        if now != last {
            last = now;
            // Clear the screen so each run starts on a fresh page.
            print!("\x1B[2J\x1B[1;1H");
            println!(
                "{} {}",
                "🔄 Change detected in".cyan().bold(),
                path.display()
            );
            run_exercise(name)?;
            banner();
        }
    }
}

/// Prints the output of `cargo test` with colors and emojis:
/// ✅ in green for passing tests, ❌ in red for failing ones.
fn report(output: &Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut saw_result = false;
    // (solution name, tests passed, tests failed), in order of appearance.
    let mut solutions: Vec<(String, u32, u32)> = vec![];

    for line in stdout.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("test ") && line.ends_with(" ... ok") {
            tally(&mut solutions, line, true);
            println!("✅ {}", line.green());
        } else if trimmed.starts_with("test ") && line.ends_with(" ... FAILED") {
            tally(&mut solutions, line, false);
            println!("❌ {}", line.red());
        } else if trimmed.starts_with("test result: ok.") {
            saw_result = true;
            println!("✅ {}", line.green().bold());
        } else if trimmed.starts_with("test result: FAILED.") {
            saw_result = true;
            println!("❌ {}", line.red().bold());
        } else if trimmed.starts_with("---- ") && trimmed.ends_with(" stdout ----") {
            // Header above a test's println! output.
            println!("👁️  {}", line.cyan().bold());
        } else {
            println!("{}", line);
        }
    }

    // A compile error produces no test results: show the compiler output.
    if !output.status.success() && !saw_result {
        let stderr = String::from_utf8_lossy(&output.stderr);
        println!("{}", stderr.red());
    }

    // Summary per solution, for exercises tested with `test_solutions!`.
    // Tests run in parallel, so print them sorted by name.
    solutions.sort();
    for (name, passed, failed) in &solutions {
        let total = passed + failed;
        if *failed == 0 {
            println!("{}", format!("✅ {name}: {passed}/{total} passed").green());
        } else {
            println!("{}", format!("❌ {name}: {passed}/{total} passed").red());
        }
    }

    if output.status.success() {
        println!("{}", "✅ All tests passed!".green().bold());
    } else {
        println!("{}", "❌ Some tests failed.".red().bold());
    }
}

/// Counts a test result towards its solution, if the test name has the
/// `tests::<solution>::<test>` shape generated by `test_solutions!`.
fn tally(solutions: &mut Vec<(String, u32, u32)>, line: &str, passed: bool) {
    let Some(name) = line
        .trim_start()
        .strip_prefix("test ")
        .and_then(|l| l.split(" ... ").next())
    else {
        return;
    };
    let Some((_, rest)) = name.split_once("::tests::") else {
        return;
    };
    let Some((solution, _test)) = rest.split_once("::") else {
        return;
    };

    let i = match solutions.iter().position(|(s, _, _)| s == solution) {
        Some(i) => i,
        None => {
            solutions.push((solution.to_string(), 0, 0));
            solutions.len() - 1
        }
    };
    if passed {
        solutions[i].1 += 1;
    } else {
        solutions[i].2 += 1;
    }
}
