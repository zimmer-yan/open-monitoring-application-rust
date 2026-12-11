use crate::config::Config;
use crate::monitor::Monitor;

mod config;
mod engine;
mod monitor;
mod error;

use std::{thread, time};

fn main() {
    let cfg = match Config::query() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Could not load config: {e}");
            std::process::exit(1);
        }
    };
    println!("{cfg:?}");
    let mut monitor = Monitor::new(&cfg);

    let one_sec = time::Duration::from_secs(1);
    loop {
        println!("Taking step");

        monitor.run_step();

        thread::sleep(one_sec);
    }
}
