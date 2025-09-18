use futures::{stream, StreamExt};
use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};
use tokio::net::TcpStream;

#[derive(Debug, Clone)]
pub struct ScanConfig {
    pub target_ip: IpAddr,
    pub ports: Vec<u16>,
    pub concurrency: usize,
    pub timeout: u64,
    pub verbose: bool,
}

impl ScanConfig {
    pub fn new(target_ip: IpAddr, ports: Vec<u16>) -> Self {
        Self {
            target_ip,
            ports,
            concurrency: 1000,
            timeout: 3,
            verbose: false,
        }
    }

    pub fn with_concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    pub fn with_timeout(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }
}

pub fn parse_ports(ports_arg: String) -> Vec<u16> {
    let mut ports: Vec<u16> = Vec::new();

    if ports_arg.contains(",") {
        let ps = ports_arg.split(",");
        for p in ps {
            if p.contains("-") {
                let range: Vec<u16> = p
                    .split('-')
                    .map(|x: &str| x.parse::<u16>().unwrap())
                    .collect();
                ports.extend(range[0]..=range[1]);
            } else if let Ok(p) = p.parse::<u16>() {
                ports.push(p);
            }
        }
    } else if ports_arg.contains("-") {
        let range: Vec<u16> = ports_arg
            .split('-')
            .map(|x: &str| x.parse::<u16>().unwrap())
            .collect();
        ports.extend(range[0]..=range[1]);
    } else if let Ok(p) = ports_arg.parse::<u16>() {
        ports.push(p);
    } else {
        ports.extend(1..=1024);
    }

    ports
}

pub async fn scan(sc: &ScanConfig) {
    if sc.verbose {
        println!(
            "[eyes] Scanning {} ports on {}",
            sc.ports.len(),
            sc.target_ip
        );
        println!("[eyes] Concurrency: {}", sc.concurrency);
        println!("[eyes] Timeout: {}", sc.timeout);
    }

    let port_stream = stream::iter(Box::new(sc.ports.clone()).into_iter());

    port_stream
        .for_each_concurrent(sc.concurrency, |port| open_port(sc, port))
        .await;

    println!("[eyes] Finished scan");
}

async fn open_port(c: &ScanConfig, port: u16) {
    let timeout = Duration::from_secs(c.timeout);
    let socket_address = SocketAddr::new(c.target_ip, port);

    match tokio::time::timeout(timeout, TcpStream::connect(&socket_address)).await {
        Ok(Ok(_)) => println!("{}: open", port),
        _ => {
            if c.verbose {
                println!("{}: closed", port);
            }
        }
    }
}

