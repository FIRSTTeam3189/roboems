use std::process::Command;

#[test]
fn seeded_cli_prints_poetry_and_separate_attribution() {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_roboems"))
            .args(["--seed", "42"])
            .output()
            .unwrap()
    };
    let first = run();
    let second = run();
    assert!(first.status.success());
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(first.stderr, second.stderr);
    let poem = String::from_utf8(first.stdout).unwrap();
    let attribution = String::from_utf8(first.stderr).unwrap();
    assert!(!poem.contains(['{', '}']));
    assert!(!poem.contains("Adapted from"));
    assert!(poem.contains("\n\n"));
    let sentences = poem
        .chars()
        .filter(|ch| matches!(ch, '.' | '?' | '!'))
        .count();
    assert!((6..=12).contains(&sentences));
    assert_eq!(
        attribution
            .lines()
            .filter(|line| line.starts_with("- "))
            .count(),
        3
    );
}

#[test]
fn default_generation_and_help_succeed() {
    let generated = Command::new(env!("CARGO_BIN_EXE_roboems"))
        .output()
        .unwrap();
    assert!(generated.status.success());
    assert!(!generated.stdout.is_empty());
    let help = Command::new(env!("CARGO_BIN_EXE_roboems"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout).unwrap().contains("Usage:"));
    assert!(help.stderr.is_empty());
}

#[test]
fn invalid_seed_fails_without_printing_a_poem() {
    let output = Command::new(env!("CARGO_BIN_EXE_roboems"))
        .args(["--seed", "-1"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("Invalid seed: -1")
    );
}
