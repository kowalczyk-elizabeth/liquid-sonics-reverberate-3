//! Minimal command-line interface for the Liquid Sonics Reverberate 3 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Liquid Sonics Reverberate 3 v2.8.3 - Windows helper\n\
     \n\
     USAGE:\n\
         liquid-sonics-reverberate-3-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Liquid Sonics Reverberate 3\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Liquid Sonics Reverberate 3 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
