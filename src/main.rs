use clap::{value_parser, Arg, ArgAction, ArgMatches, Command};
use eyes::{parse_ports, scan_internal, ScanConfig};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Convert CLI args into `ScanConfig`
    let cli = init_cli();
    let args = cli.get_matches();
    let scan_config = init_scan_config(args);

    // Begin scan
    scan_internal(scan_config).await;

    Ok(())
}

/// Creates and configures the CLI argument structure
fn init_cli() -> Command {
    Command::new("eyes")
        // <target>
        .arg(
            Arg::new("target")
                .help("The IP to scan")
                .required(true)
                .index(1),
        )
        // --verbose
        .arg(
            Arg::new("verbose")
                .help("Display detailed information")
                .long("verbose")
                .short('v')
                .action(ArgAction::SetTrue),
        )
        // --ports <arg>
        .arg(
            Arg::new("ports")
                .help("List of ports to scan")
                .long("ports")
                .short('p')
                .default_value("1-1024"),
        )
        // --concurrency <arg>
        .arg(
            Arg::new("concurrency")
                .help("Number of simultaneous scanners")
                .long("concurrency")
                .short('c')
                .value_parser(value_parser!(usize))
                .default_value("1000"),
        )
        // --timeout <arg>
        .arg(
            Arg::new("timeout")
                .help("Connection timeout")
                .long("timeout")
                .short('t')
                .value_parser(value_parser!(u64))
                .default_value("3"),
        )
        // print help if no cli args are given
        .arg_required_else_help(true)
}

/// Converts CLI args into a `ScanConfig` instance
fn init_scan_config(args: ArgMatches) -> ScanConfig {
    // Prepare host address
    let target = args.get_one::<String>("target").expect("required");
    let sockaddr: SocketAddr = format!("{}:0", target).parse().unwrap();
    let target_ip = sockaddr.ip();

    // Optional CLI params
    let verbose = args.get_flag("verbose");
    let concurrency = match args.get_one::<usize>("concurrency") {
        Some(c) => *c,
        _ => 1000,
    };
    let ports = match args.get_one::<String>("ports") {
        Some(p) => parse_ports(String::from(p)),
        _ => parse_ports(String::from("1-1024")),
    };
    let timeout = match args.get_one::<u64>("timeout") {
        Some(t) => *t,
        _ => 3,
    };

    // Build config
    ScanConfig::new_internal(target_ip, ports)
        .with_concurrency_internal(concurrency)
        .with_timeout_internal(timeout)
        .with_verbose_internal(verbose)
}
