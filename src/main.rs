use clap::Parser;
use std::fs::read_to_string;

use ::lox_rust::lexing::Lexer;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    source: SourceInputs,
}

#[derive(Parser, Debug)]
#[group(required = true, multiple = false)]
struct SourceInputs {
    /// path to the script to execute
    #[arg(long)]
    path: Option<String>,

    /// raw source to exectute
    #[arg(long)]
    prompt: Option<String>,
}

fn main() {
    let args = Args::parse();

    if let Some(path) = args.source.path {
        run_file(path.as_str());
    } else if let Some(prompt) = args.source.prompt {
        run_prompt(prompt.as_str());
    }
}

fn run_file(path: &str) {
    let source = read_to_string(path).unwrap();
    run(path, source.as_str());
}

fn run_prompt(source: &str) {
    let mut count = 0;
    for line in source.lines() {
        println!("line {count}: \"{line}\"");
        run("argument-prompt", line);
        count += 1;
    }
}

fn run(filepath: &str, source: &str) {
    let mut lexer = Lexer::new(filepath, source);
    let tokens = lexer.scan_tokens().unwrap();
    for token in tokens {
        println!("{:?}", token);
    }
}
