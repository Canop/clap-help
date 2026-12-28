use clap::{Arg, ArgAction, Command};
use clap_help::{Printer, TEMPLATE_OPTIONS};

fn assert_option_metadata(template: &str) {
    let cmd = Command::new("demo")
        .disable_help_flag(true)
        .arg(
            Arg::new("mode")
                .long("mode")
                .help("Execution mode")
                .value_parser(["fast", "slow"])
                .default_value("fast"),
        )
        .arg(
            Arg::new("format")
                .long("format")
                .help("Output format")
                .value_parser(["json", "text"])
                .default_value("json"),
        )
        .arg(
            Arg::new("verbose")
                .long("verbose")
                .help("Verbose output")
                .action(ArgAction::SetTrue),
        );

    let printer = Printer::new(cmd).with_width(160);
    let mut buffer = Vec::new();
    printer.write_template(&mut buffer, template).unwrap();
    let output = String::from_utf8(buffer).unwrap();

    let mode = output.lines().find(|line| line.contains("--mode")).unwrap();
    assert!(mode.contains("Possible values:"), "{output}");
    assert!(mode.contains("slow"), "{output}");
    assert!(mode.contains("Default:"), "{output}");
    assert_eq!(mode.matches("fast").count(), 2, "{output}");
    let format = output
        .lines()
        .find(|line| line.contains("--format"))
        .unwrap();
    assert!(format.contains("Possible values:"), "{output}");
    assert!(format.contains("text"), "{output}");
    assert!(format.contains("Default:"), "{output}");
    assert_eq!(format.matches("json").count(), 2, "{output}");
    let verbose = output
        .lines()
        .find(|line| line.contains("--verbose"))
        .unwrap();
    assert!(!verbose.contains("Possible values:"), "{output}");
    assert!(!verbose.contains("Default:"), "{output}");
    assert_eq!(output.matches("Possible values:").count(), 2, "{output}");
    assert_eq!(output.matches("Default:").count(), 2, "{output}");
}

#[test]
fn option_metadata_stays_in_corresponding_default_table_row() {
    assert_option_metadata(TEMPLATE_OPTIONS);
}

#[test]
fn option_metadata_stays_in_corresponding_custom_template_row() {
    assert_option_metadata(
        "${option-lines
${long}: ${help}${possible_values}${default}
}
",
    );
}
