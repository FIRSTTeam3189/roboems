mod generator;
mod templates;
mod vocabulary;

use std::process::ExitCode;

use rand::{SeedableRng, rngs::StdRng};

const HELP: &str = "Roboems - robotics-themed mad-lib poetry

Usage: roboems [--seed <unsigned integer>]
       roboems --help

Generate three randomized public-domain poem excerpts (repeats allowed).
Use --seed to reproduce a poem with the same application version.";

enum Options {
    Help,
    Generate { seed: Option<u64> },
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut args = args.into_iter();
    let mut seed = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" if seed.is_none() => {
                if args.next().is_some() {
                    return Err("--help must be used alone".into());
                }
                return Ok(Options::Help);
            }
            "--seed" if seed.is_none() => {
                let value = args.next().ok_or("--seed requires an unsigned integer")?;
                seed = Some(
                    value
                        .parse()
                        .map_err(|_| format!("Invalid seed: {value}"))?,
                );
            }
            _ => return Err(format!("Unexpected argument: {arg}")),
        }
    }
    Ok(Options::Generate { seed })
}

fn run() -> Result<(), String> {
    let options = parse_args(std::env::args().skip(1))?;
    let Options::Generate { seed } = options else {
        println!("{HELP}");
        return Ok(());
    };
    let mut rng = match seed {
        Some(seed) => StdRng::seed_from_u64(seed),
        None => StdRng::try_from_os_rng()
            .map_err(|error| format!("Cannot initialize randomness: {error}"))?,
    };
    let sections = generator::generate(templates::TEMPLATES, &mut rng)?;
    let output = sections
        .iter()
        .map(|section| section.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    println!("{output}");
    eprintln!("\nAdapted from public-domain poems:");
    for section in &sections {
        let source = &templates::TEMPLATES[section.template_index];
        eprintln!(
            "- {} by {} ({})",
            source.title, source.author, source.published
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}\n\n{HELP}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_seed_and_help() {
        assert!(matches!(
            parse_args(Vec::new()).unwrap(),
            Options::Generate { seed: None }
        ));
        assert!(matches!(
            parse_args(["--seed".into(), "42".into()]).unwrap(),
            Options::Generate { seed: Some(42) }
        ));
        assert!(matches!(
            parse_args(["--help".into()]).unwrap(),
            Options::Help
        ));
    }

    #[test]
    fn rejects_invalid_arguments() {
        for args in [
            vec!["--seed"],
            vec!["--seed", "-1"],
            vec!["--seed", "not-a-number"],
            vec!["--seed", "18446744073709551616"],
            vec!["--seed", "1", "--seed", "2"],
            vec!["--help", "--seed", "1"],
            vec!["--unknown"],
        ] {
            assert!(parse_args(args.into_iter().map(str::to_owned)).is_err());
        }
    }
}
