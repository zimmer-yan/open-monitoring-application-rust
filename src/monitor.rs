use crate::config::{Config, MonitorSpec};
use crate::engine::eval_rule;
use serde::Serialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct MonitorState {
    consecutive_failures: u32,
    last_run: Instant,
}

pub struct Monitor<'a> {
    pub config: &'a Config,
    states: HashMap<String, MonitorState>,
    http_client: reqwest::blocking::Client,
}

impl<'a> Monitor<'a> {
    pub fn new(config: &'a Config) -> Self {
        let years = 10u64;
        let ten_years = Duration::from_secs(60 * 60 * 24 * 365 * years);
        let last_run = Instant::now()
            .checked_sub(ten_years)
            .unwrap_or_else(Instant::now);

        let mut states = HashMap::with_capacity(config.monitors.len());
        for name in config.monitors.keys() {
            states.insert(
                name.clone(),
                MonitorState {
                    consecutive_failures: 0,
                    last_run,
                },
            );
        }

        Self {
            config,
            states,
            http_client: reqwest::blocking::Client::new(),
        }
    }

    pub fn run_step(&mut self) {
        for (name, monitor) in &self.config.monitors {
            self.run_monitor(name, monitor);
        }
    }

    fn run_monitor(&mut self, name: &String, monitor: &MonitorSpec) {
        let mut signal_error: Option<(String, u32)> = None;
        {
            let Some(state) = self.states.get_mut(name) else {
                panic!("States do not contain `{name}`");
            };
            if !should_run(state, monitor) {
                return;
            }
            state.last_run = Instant::now();

            match eval_rule(&monitor.rule) {
                Ok(()) => {
                    state.consecutive_failures = 0;
                    return;
                }
                Err(error) => {
                    state.consecutive_failures += 1;
                    eprintln!("Monitor {name} failed with error `{error}`");
                    if state.consecutive_failures >= monitor.signal_after_subsequent_fails {
                        signal_error = Some((error.details, state.consecutive_failures));
                    }
                }
            };
        }

        if let Some((error, consecutive_failures)) = signal_error {
            self.signal_failure(name, &monitor.failure_webhook, &error, consecutive_failures);
        }
    }

    fn signal_failure(
        &self,
        monitor_name: &str,
        webhook_url: &str,
        error_message: &str,
        consecutive_failures: u32,
    ) {
        #[derive(Serialize)]
        struct FailurePayload<'a> {
            monitor_name: &'a str,
            error_message: &'a str,
            consecutive_failures: u32,
        }

        let payload = FailurePayload {
            monitor_name,
            error_message,
            consecutive_failures,
        };

        if let Err(error) = self.http_client.post(webhook_url).json(&payload).send() {
            eprintln!("Webhook request failed for `{webhook_url}`: {error}");
        }
    }
}

fn should_run(state: &MonitorState, monitor: &MonitorSpec) -> bool {
    let now = Instant::now();

    now.duration_since(state.last_run) >= Duration::from_secs(monitor.run_interval)
}
