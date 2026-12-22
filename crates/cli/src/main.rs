//! Command-line companion for Tabard. `tabard-cli help` lists everything it can do.

mod args;
mod commands;
mod samples;

use args::{nearest, Args, OPTIONS};
use commands::{Command, Failure, COMMANDS};
use std::fmt::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(e)) => {
            eprintln!("tabard-cli: {e}");
            ExitCode::from(2)
        }
        Err(Failure::Run(e)) => {
            eprintln!("tabard-cli: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), Failure> {
    let mut args = Args::parse(args).map_err(Failure::Usage)?;
    if args.words.is_empty() {
        say(&overview());
        return Ok(());
    }
    let mut name = args.words.remove(0);
    let help = name == "help" || args.has("help");
    if name == "help" {
        if args.words.is_empty() {
            say(&overview());
            return Ok(());
        }
        name = args.words.remove(0);
    }
    let command = find(&name)?;
    if help {
        say(&manual(command));
        return Ok(());
    }
    let hint = |e: String| Failure::Usage(format!("{e}\nUsage: tabard-cli {}\nMore: tabard-cli help {}", command.usage, command.name));
    args.allow(command.options).map_err(hint)?;
    if !command.words.contains(&args.words.len()) {
        return Err(hint(if args.words.len() < *command.words.start() { "something is missing".into() } else { "too many arguments".into() }));
    }
    (command.run)(&args).map_err(|e| match e {
        Failure::Usage(e) => hint(e),
        run => run,
    })
}

fn find(name: &str) -> Result<&'static Command, Failure> {
    COMMANDS.iter().find(|c| c.name == name).ok_or_else(|| {
        let guess = nearest(name, COMMANDS.iter().map(|c| c.name)).map_or(String::new(), |n| format!(" Did you mean {n}?"));
        Failure::Usage(format!("there is no command {name:?}.{guess}\nTry: tabard-cli help"))
    })
}

/// Prints without failing when the reader has gone away (`tabard-cli list charges | head`).
pub fn say(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{}", text.trim_end());
}

fn overview() -> String {
    let mut s = String::from("Tabard draws flags, coats of arms, seals and badges.\n\n");
    for c in COMMANDS {
        let _ = writeln!(s, "  tabard-cli {:<42} {}", c.usage.split(" [--").next().unwrap_or(c.usage), c.about);
    }
    s + "\nA design is a .tabard file, - for standard input, or template:ID for a ready-made one.\n\
         tabard-cli help COMMAND shows options and examples.\n\
         Exit code: 0 = done, 1 = something failed, 2 = the command line was not understood.\n"
}

fn manual(c: &Command) -> String {
    let mut s = format!("tabard-cli {}\n\n{}\n", c.usage, c.about);
    if !c.more.is_empty() {
        let _ = writeln!(s, "{}", c.more);
    }
    if !c.options.is_empty() {
        s.push_str("\nOptions:\n");
    }
    for o in OPTIONS.iter().filter(|o| c.options.contains(&o.name)) {
        let _ = writeln!(s, "  {:<22} {}", format!("--{} {}", o.name, o.value.unwrap_or("")), o.help);
    }
    s.push_str("\nExamples:\n");
    for e in c.examples {
        let _ = writeln!(s, "  tabard-cli {e}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fails(line: &str) -> Failure {
        run(line.split_whitespace().map(String::from)).unwrap_err()
    }

    #[test]
    fn command_table_is_sound() {
        for c in COMMANDS {
            assert!(c.usage.starts_with(c.name) && !c.examples.is_empty(), "{}", c.name);
            for o in c.options {
                assert!(OPTIONS.iter().any(|k| k.name == *o), "{}: --{o}", c.name);
            }
            for e in c.examples {
                // Examples must be accepted: right command, options and number of words.
                let a = Args::parse(split(e)).unwrap_or_else(|m| panic!("{e}: {m}"));
                assert_eq!(a.words[0], c.name);
                assert_eq!(a.allow(c.options), Ok(()), "{e}");
                assert!(c.words.contains(&(a.words.len() - 1)), "{e}");
            }
            assert!(manual(c).contains(c.about) && overview().contains(c.name));
        }
        assert!(OPTIONS.iter().all(|o| o.name == "help" || COMMANDS.iter().any(|c| c.options.contains(&o.name))));
    }

    /// Splits at spaces outside double quotes.
    fn split(line: &str) -> Vec<String> {
        line.split('"')
            .enumerate()
            .flat_map(|(i, part)| if i % 2 == 1 { vec![part.to_string()] } else { part.split_whitespace().map(String::from).collect() })
            .collect()
    }

    #[test]
    fn mistakes_are_usage_errors() {
        for (line, hint) in [
            ("rendr a b", "render"),
            ("render", "missing"),
            ("render a b c d", "too many"),
            ("describe a --size 4", "--size has no effect"),
            ("list charge", "charges"),
            ("render template:blank_shield out.doc", "doc"),
            ("render template:blank_shield out.png --size 0", "between"),
            ("render template:blank_shield out.png --style flta", "flat"),
            ("random out.png --colours azure/blurple", "blurple"),
            ("random out.png --charge qqqqzzzz", "no charge"),
            ("sheet random out.png 100 druyd", "druid"),
            ("sheet styles out.jpg", ".png"),
            ("mockup con template:blank_shield out.png", "coin"),
        ] {
            let Failure::Usage(e) = fails(line) else { panic!("{line}") };
            assert!(e.contains(hint), "{line}: {e}");
        }
        assert!(matches!(fails("describe /no/such/file.tabard"), Failure::Run(_)));
    }

    #[test]
    fn everyday_names_are_understood() {
        assert_eq!(commands::known("style", "Stained glass", tabard_core::style::ALL).unwrap(), "stained_glass");
        assert!(tabard_core::charges::get(commands::known_charge("stag").unwrap()).unwrap().name.contains("Stag"));
        assert_eq!(commands::known_colours("azure/or").unwrap().len(), 2);
    }

    #[test]
    fn renders_files() {
        let dir = std::env::temp_dir().join(format!("tabard-cli-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = |n: &str| dir.join(n).to_string_lossy().into_owned();
        let go = |a: &[&str]| run(a.iter().map(|s| s.to_string()));
        go(&["render", "template:blank_shield", &path("a.tabard")]).unwrap();
        go(&["render", &path("a.tabard"), &path("b.png"), "--size", "80", "--background", "#ff0000"]).unwrap();
        go(&["convert", &path(""), "--to", "webp", "--out", &path("sub"), "--size", "40"]).unwrap();
        go(&["wave", &path("a.tabard"), &path("w.gif"), "--size", "48", "--seconds", "0.2", "--sky", "plain"]).unwrap();
        for (name, magic) in [("b.png", b"\x89PNG".as_slice()), ("sub/a.webp", b"RIFF"), ("w.gif", b"GIF89a")] {
            assert!(std::fs::read(dir.join(name)).unwrap().starts_with(magic), "{name}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
