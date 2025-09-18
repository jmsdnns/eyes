#![allow(non_local_definitions)]

use futures::{stream, StreamExt};
use pyo3::prelude::*;
use pyo3_asyncio::tokio::future_into_py;
use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};
use tokio::net::TcpStream;

#[pyclass]
#[derive(Debug, Clone)]
pub struct ScanConfig {
    #[pyo3(get, set)]
    pub target_ip: String,
    #[pyo3(get, set)]
    pub ports: Vec<u16>,
    #[pyo3(get, set)]
    pub concurrency: usize,
    #[pyo3(get, set)]
    pub timeout: u64,
    #[pyo3(get, set)]
    pub verbose: bool,

    // internal field for actual IP parsing
    pub(crate) parsed_ip: IpAddr,
}

#[pymethods]
impl ScanConfig {
    #[new]
    pub fn new(target_ip: String, ports: Vec<u16>) -> PyResult<Self> {
        let parsed_ip: IpAddr = target_ip.parse().map_err(|_| {
            PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
                "Invalid IP address: {}",
                target_ip
            ))
        })?;

        Ok(Self {
            target_ip,
            ports,
            concurrency: 1000,
            timeout: 3,
            verbose: false,
            parsed_ip,
        })
    }

    pub fn with_concurrency(&mut self, concurrency: usize) {
        self.concurrency = concurrency;
    }

    pub fn with_timeout(&mut self, timeout: u64) {
        self.timeout = timeout;
    }

    pub fn with_verbose(&mut self, verbose: bool) {
        self.verbose = verbose;
    }
}

impl ScanConfig {
    pub fn new_internal(target_ip: IpAddr, ports: Vec<u16>) -> Self {
        Self {
            target_ip: target_ip.to_string(),
            ports,
            concurrency: 1000,
            timeout: 3,
            verbose: false,
            parsed_ip: target_ip,
        }
    }

    pub fn with_concurrency_internal(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    pub fn with_timeout_internal(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_verbose_internal(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }
}

#[pyfunction]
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

#[pyfunction]
pub fn scan<'a>(py: Python<'a>, sc: &ScanConfig) -> PyResult<&'a PyAny> {
    let sc_clone = sc.clone();
    future_into_py(py, async move {
        scan_internal(sc_clone).await;
        Ok(())
    })
}

pub async fn scan_internal(sc: ScanConfig) {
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
        .for_each_concurrent(sc.concurrency, |port| open_port(&sc, port))
        .await;

    println!("[eyes] Finished scan");
}

async fn open_port(c: &ScanConfig, port: u16) {
    let timeout = Duration::from_secs(c.timeout);
    let socket_address = SocketAddr::new(c.parsed_ip, port);

    match tokio::time::timeout(timeout, TcpStream::connect(&socket_address)).await {
        Ok(Ok(_)) => println!("{}: open", port),
        _ => {
            if c.verbose {
                println!("{}: closed", port);
            }
        }
    }
}

#[pymodule]
fn eyes(_py: Python<'_>, m: &PyModule) -> PyResult<()> {
    m.add_class::<ScanConfig>()?;
    m.add_function(wrap_pyfunction!(parse_ports, m)?)?;
    m.add_function(wrap_pyfunction!(scan, m)?)?;
    Ok(())
}
