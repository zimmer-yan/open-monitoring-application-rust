use crate::config::Config;
use crate::monitor::Monitor;

mod config;
mod engine;
mod monitor;

use std::{thread, time};

fn main() {
    let cfg = match Config::query() {
        Ok(cfg) => cfg,
        Err(e) => {
            println!("Could not load config: {e}");
            return;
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
