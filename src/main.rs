use rustyline::{DefaultEditor, error::ReadlineError};
use simplesl::{Code, Interpreter, Source, variable::Variable};
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args();
    if args.len() > 2 {
        eprintln!("Too many arguments");
        return ExitCode::FAILURE;
    }
    if let Some(path) = args.nth(1) {
        return run_from_file(path);
    }
    run_shell().map_or_else(
        |error| {
            eprintln!("{error}");
            ExitCode::FAILURE
        },
        |_| ExitCode::SUCCESS,
    )
}

fn run_shell() -> Result<(), Box<dyn std::error::Error>> {
    let mut interpreter = Interpreter::with_stdlib();
    let mut rl = DefaultEditor::new()?;
    loop {
        let readline = rl.readline("> ");
        let line = match readline {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => return Ok(()),
            Err(err) => return Err(Box::new(err)),
        };
        rl.add_history_entry(&line)?;
        if let Some(variable) = parse_exec_print_error(&mut interpreter, Source::new("REPL", line))?
        {
            println!("{variable:?}")
        }
    }
}

fn run_from_file(path: String) -> ExitCode {
    let Ok(source) = Source::load(path).inspect_err(|error| eprintln!("{error}")) else {
        return ExitCode::FAILURE;
    };
    let mut interpreter = Interpreter::with_stdlib();
    match parse_exec_print_error(&mut interpreter, source) {
        Ok(Some(_)) => ExitCode::SUCCESS,
        Ok(None) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Failed to report diagnostic: {error}");
            ExitCode::FAILURE
        }
    }
}

fn parse_exec_print_error(
    interpreter: &mut Interpreter,
    source: Source,
) -> Result<Option<Variable>, codespan_reporting::files::Error> {
    let code = match Code::parse(interpreter, source) {
        Ok(code) => code,
        Err(error) => {
            error.report()?;
            return Ok(None);
        }
    };
    Ok(code
        .exec_unscoped(interpreter)
        .inspect_err(|error| eprintln!("{error}"))
        .ok())
}
