use cli_table::{format::Justify, print_stdout, Cell, Style, Table};
use colored::*;
use std::io::{self, Write};
use regex::Regex;
use std::{
    collections::{hash_map::DefaultHasher, BTreeMap, HashMap},
    hash::{Hash, Hasher},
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
            let run = run_tests(None)?;
            print_run(&run, &exercises, &|_| true);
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

        if !watch_exercise(exc, &exercises, &input)? {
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

type Exercises<'a> = BTreeMap<i32, &'a str>;

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// "pig_latin" -> "Pig Latin"
fn title(name: &str) -> String {
    name.split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().chain(c).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// 🏋🏻 6. Pig Latin 🏋🏻
fn print_header(number: i32, name: &str) {
    println!(
        "\n{}",
        format!("🏋🏻 {number}. {} 🏋🏻", title(name)).bold().yellow()
    );
}

/// One test of one solution.
struct TestResult {
    name: String,
    passed: bool,
    /// What the test printed (println! output, panic message).
    stdout: String,
}

/// All the tests of one solution of one exercise.
struct Group {
    exercise: String,
    solution: String,
    tests: Vec<TestResult>,
    /// Source of the solution's `fn`, used to detect changes on save.
    source: String,
    /// Position of the `fn` in the file, to show solutions in file order.
    position: usize,
}

impl Group {
    fn passed(&self) -> usize {
        self.tests.iter().filter(|t| t.passed).count()
    }

    fn ok(&self) -> bool {
        self.passed() == self.tests.len()
    }

    fn summary(&self) -> String {
        format!(
            "{} › {}: {}/{} passed",
            self.exercise,
            self.solution,
            self.passed(),
            self.tests.len()
        )
    }
}

struct Run {
    output: Output,
    groups: Vec<Group>,
}

/// Runs `cargo test` (optionally filtered) and groups the results by
/// exercise and solution.
fn run_tests(filter: Option<&str>) -> io::Result<Run> {
    // --show-output prints the println! output of passing tests too
    // (failing tests always show it).
    let mut args = vec!["test", "--", "--show-output"];
    args.extend(filter);
    let output = Command::new("cargo").args(args).output()?;
    let groups = parse_groups(&String::from_utf8_lossy(&output.stdout));
    Ok(Run { output, groups })
}

/// Splits `exercises::pig_latin::tests::solution1::test1` into
/// ("pig_latin", "solution1", "test1"). Tests that don't use
/// `test_solutions!` (`exercises::pig_latin::tests::test1`) are grouped
/// under the exercise name.
fn split_test_path(path: &str) -> Option<(String, String, String)> {
    let (module, rest) = path.split_once("::tests::")?;
    let exercise = module.rsplit("::").next()?.to_string();
    match rest.split_once("::") {
        Some((solution, test)) => Some((exercise, solution.to_string(), test.to_string())),
        None => Some((exercise.clone(), exercise, rest.to_string())),
    }
}

fn parse_groups(stdout: &str) -> Vec<Group> {
    let mut results: Vec<(String, bool)> = vec![];
    let mut outputs: HashMap<String, Vec<&str>> = HashMap::new();
    let mut current: Option<String> = None;

    for line in stdout.lines() {
        if let Some(header) = line
            .strip_prefix("---- ")
            .and_then(|l| l.strip_suffix(" stdout ----"))
        {
            current = Some(header.to_string());
            outputs.entry(header.to_string()).or_default();
        } else if line == "successes:" || line == "failures:" {
            current = None;
        } else if let Some(name) = &current {
            outputs.get_mut(name).unwrap().push(line);
        } else if let Some(rest) = line.strip_prefix("test ") {
            if let Some(name) = rest.strip_suffix(" ... ok") {
                results.push((name.to_string(), true));
            } else if let Some(name) = rest.strip_suffix(" ... FAILED") {
                results.push((name.to_string(), false));
            }
        }
    }

    let mut groups: Vec<Group> = vec![];
    for (path, passed) in results {
        let Some((exercise, solution, test)) = split_test_path(&path) else {
            continue;
        };
        let stdout = outputs
            .get(&path)
            .map(|lines| lines.join("\n").trim_end().to_string())
            .unwrap_or_default();
        let test = TestResult { name: test, passed, stdout };

        match groups
            .iter_mut()
            .find(|g| g.exercise == exercise && g.solution == solution)
        {
            Some(g) => g.tests.push(test),
            None => {
                let file = fs::read_to_string(
                    Path::new("src/exercises").join(format!("{exercise}.rs")),
                )
                .unwrap_or_default();
                let found = fn_source(&file, &solution);
                groups.push(Group {
                    position: found.map_or(usize::MAX, |(p, _)| p),
                    // Single-solution exercises: watch the whole file.
                    source: found.map_or(file.clone(), |(_, s)| s.to_string()),
                    exercise,
                    solution,
                    tests: vec![test],
                });
            }
        }
    }

    // Tests run in parallel: restore a stable order.
    for g in &mut groups {
        g.tests
            .sort_by(|a, b| (a.name.len(), &a.name).cmp(&(b.name.len(), &b.name)));
    }
    groups
}

/// Finds `fn <name>` in a file and returns its position and source,
/// up to the closing brace of its body.
fn fn_source<'a>(file: &'a str, name: &str) -> Option<(usize, &'a str)> {
    let re = Regex::new(&format!(r"(?m)^\s*(pub\s+)?fn\s+{}\s*[<(]", regex::escape(name))).ok()?;
    let start = re.find(file)?.start();
    let open = start + file[start..].find('{')?;
    let mut depth = 0;
    for (i, c) in file[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((start, &file[start..=open + i]));
                }
            }
            _ => {}
        }
    }
    None
}

/// Prints every solution of a run. Solutions for which `expand` returns
/// false are folded into a single line, listed first, so the expanded
/// ones end up at the bottom of the terminal, next to the prompt.
fn print_run(run: &Run, exercises: &Exercises, expand: &dyn Fn(&Group) -> bool) {
    let mut groups: Vec<&Group> = run.groups.iter().collect();
    let number = |exercise: &str| {
        exercises
            .iter()
            .find(|(_, v)| **v == exercise)
            .map_or(i32::MAX, |(k, _)| *k)
    };
    groups.sort_by_key(|g| (number(&g.exercise), g.position, g.solution.clone()));

    // A compile error produces no test results: show the compiler output.
    if groups.is_empty() {
        let stderr = String::from_utf8_lossy(&run.output.stderr);
        println!("{}", stderr.red());
    }

    let (shown, folded): (Vec<&Group>, Vec<&Group>) =
        groups.into_iter().partition(|g| expand(g));

    for g in &folded {
        println!(
            "{}",
            format!("🟢 {} (unchanged, hidden)", g.summary()).green().dimmed()
        );
    }

    let mut last_exercise = "";
    for g in &shown {
        // In `all` mode, a header above each exercise.
        if run.groups.iter().any(|o| o.exercise != g.exercise) && g.exercise != last_exercise {
            print_header(number(&g.exercise), &g.exercise);
        }
        last_exercise = &g.exercise;
        print_group(g);
    }

    let passed = run.groups.iter().filter(|g| g.ok()).count();
    let total = run.groups.len();
    if run.output.status.success() {
        println!(
            "{}",
            format!("✅ All tests passed! ({passed}/{total} solutions)").green().bold()
        );
    } else {
        println!(
            "{}",
            format!("❌ Some tests failed. ({passed}/{total} solutions passed)")
                .red()
                .bold()
        );
    }
}

fn print_group(g: &Group) {
    println!(
        "\n🚀🚀🚀🚀🚀🚀🚀 {}",
        format!("{} › {}", g.exercise, g.solution).cyan().bold()
    );
    for t in &g.tests {
        if t.passed {
            println!("✅ {}", t.name.green());
        } else {
            println!("❌ {}", t.name.red());
        }
        for line in t.stdout.lines() {
            println!("   {} {}", "│".dimmed(), line);
        }
    }
    if g.ok() {
        println!("{}", format!("✅ {}", g.summary()).green().bold());
        println!("🟢🟢🟢🟢🟢🟢🟢");
    } else {
        println!("{}", format!("❌ {}", g.summary()).red().bold());
        println!("🔴🔴🔴🔴🔴🔴🔴");
    }
}

/// What a solution looked like on the previous run.
struct Seen {
    ok: bool,
    source_hash: u64,
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Runs the exercise's tests, then runs them again every time its file is
/// saved, until the user presses Enter. Returns false if stdin was closed.
///
/// The first run shows every solution. On later runs, solutions that
/// passed and whose `fn` didn't change are folded into one line, so the
/// attention goes to the failing or just-edited ones.
fn watch_exercise(number: i32, exercises: &Exercises, input: &Receiver<String>) -> io::Result<bool> {
    let name = exercises[&number];
    let path = Path::new("src/exercises").join(format!("{name}.rs"));
    let mut last = modified(&path);
    let mut seen: HashMap<String, Seen> = HashMap::new();

    let run_and_print = |seen: &mut HashMap<String, Seen>| -> io::Result<()> {
        let run = run_tests(Some(name))?;
        let first_run = seen.is_empty();
        print_run(&run, exercises, &|g| {
            first_run
                || !g.ok()
                || seen
                    .get(&g.solution)
                    .map_or(true, |s| !s.ok || s.source_hash != hash(&g.source))
        });
        // Keep the last state when the build fails (no results).
        if !run.groups.is_empty() {
            seen.clear();
            for g in &run.groups {
                seen.insert(
                    g.solution.clone(),
                    Seen { ok: g.ok(), source_hash: hash(&g.source) },
                );
            }
        }
        Ok(())
    };

    let banner = || {
        println!(
            "{} {} ({})",
            "👀 Watching".cyan().bold(),
            path.display(),
            "press Enter to go back to the menu".yellow()
        );
    };

    print_header(number, name);
    run_and_print(&mut seen)?;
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
            print_header(number, name);
            println!(
                "{} {}",
                "🔄 Change detected in".cyan().bold(),
                path.display()
            );
            run_and_print(&mut seen)?;
            banner();
        }
    }
}
