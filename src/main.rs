use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let code = run(env::args().skip(1).collect());
    std::process::exit(code);
}

fn run(args: Vec<String>) -> i32 {
    match args.first().map(String::as_str) {
        None => {
            print_help();
            0
        }
        Some("-h") | Some("--help") => {
            print_help();
            0
        }
        Some("--version") => {
            println!("coddyy {VERSION}");
            0
        }
        Some("edit") => edit_command(&args[1..]),
        Some("run") => run_command(&args[1..]),
        Some("test") => run_external("cargo", &["test".to_string()]),
        Some(command) => {
            eprintln!("unknown command: {command}");
            2
        }
    }
}

fn print_help() {
    println!(
        "Coddyy {VERSION}\nA free, local CLI coding assistant.\n\nUsage:\n  coddyy edit <path> --find <old> --replace <new>\n  coddyy run -- <command> [args...]\n  coddyy test\n  coddyy --version"
    );
}

fn edit_command(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        eprintln!("edit: a file path is required");
        return 2;
    };
    if path.starts_with("--") {
        eprintln!("edit: a file path is required");
        return 2;
    }

    let mut find: Option<String> = None;
    let mut replace: Option<String> = None;
    let mut index = 1;
    while index < args.len() {
        let option = args[index].as_str();
        if option != "--find" && option != "--replace" {
            eprintln!("edit: unknown option: {option}");
            return 2;
        }
        index += 1;
        let Some(value) = args.get(index) else {
            eprintln!("edit: {option} requires a value");
            return 2;
        };
        if option == "--find" {
            find = Some(value.clone());
        } else {
            replace = Some(value.clone());
        }
        index += 1;
    }

    let (Some(old), Some(new)) = (find, replace) else {
        eprintln!("edit: --find and --replace are required");
        return 2;
    };
    if old.is_empty() {
        eprintln!("edit: --find must not be empty");
        return 2;
    }

    let path = PathBuf::from(path);
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("edit: {error}");
            return 1;
        }
    };
    let count = content.matches(old.as_str()).count();
    if count != 1 {
        eprintln!(
            "edit: expected exactly one occurrence in {}, found {count}",
            path.display()
        );
        return 1;
    }
    if let Err(error) = fs::write(
        &path,
        content.replacen(old.as_str(), new.as_str(), 1),
    ) {
        eprintln!("edit: {error}");
        return 1;
    }
    0
}

fn run_command(args: &[String]) -> i32 {
    let command = match args.first() {
        Some(option) if option.as_str() == "--" => &args[1..],
        _ => args,
    };
    let Some((program, args)) = command.split_first() else {
        eprintln!("run: a command is required");
        return 2;
    };
    run_external(program, args)
}

fn run_external(program: &str, args: &[String]) -> i32 {
    match Command::new(program).args(args).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("{program}: {error}");
            1
        }
    }
}
