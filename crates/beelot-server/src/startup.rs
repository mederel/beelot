//! The start-up line (US-289): one info line that says which optional features are on or off, with the database and
//! the server versions. It shows no value: a secret, a URL or a token never reaches the log, only whether it is set.

use crate::config::Config;

/// The optional features the start-up line reports, each on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Features {
    /// The daily deal, on when `BEELOT_DAILY_DEAL_SECRET` is set.
    pub daily_deal: bool,
    /// The aggregate landing-view counters (`BEELOT_PRODUCT_COUNTERS`, US-286).
    pub product_counters: bool,
    /// The web client's spans, taken when they are asked for and exported (`BEELOT_BROWSER_TRACES`, US-158).
    pub browser_traces: bool,
    /// The OpenTelemetry export of the logs, the metrics and the spans, in that order (US-154 to US-156).
    pub otlp: [bool; 3],
}

impl Features {
    /// The features of `config`, with the browser traces and the OpenTelemetry signals as they are running.
    pub fn new(config: &Config, browser_traces: bool, otlp: [bool; 3]) -> Self {
        Self {
            daily_deal: !config.daily_deal_secret.trim().is_empty(),
            product_counters: config.product_counters,
            browser_traces,
            otlp,
        }
    }

    /// The start-up line: each feature on or off, then the database and the server versions.
    pub fn line(&self, database: &str, server: &str) -> String {
        let state = |on: bool| if on { "on" } else { "off" };
        let [logs, metrics, traces] = self.otlp;
        format!(
            "start-up features: daily deal {}, product counters {}, browser traces {}, OTLP logs {}, OTLP metrics {}, OTLP traces {}; database {database}; server {server}",
            state(self.daily_deal),
            state(self.product_counters),
            state(self.browser_traces),
            state(logs),
            state(metrics),
            state(traces),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_every_feature_off_each_one_reads_off() {
        let features = Features::new(&Config::default(), false, [false; 3]);
        assert_eq!(
            features.line("MariaDB 11.4.2", "1.0.0"),
            "start-up features: daily deal off, product counters off, browser traces off, OTLP logs off, OTLP metrics off, OTLP traces off; database MariaDB 11.4.2; server 1.0.0"
        );
    }

    #[test]
    fn with_every_feature_on_each_one_reads_on_and_no_value_is_shown() {
        let config = Config::from_vars(|name| match name {
            "BEELOT_DAILY_DEAL_SECRET" => Some("daily-secret-value".into()),
            "BEELOT_PRODUCT_COUNTERS" => Some("true".into()),
            _ => None,
        })
        .expect("the variables are valid");
        let features = Features::new(&config, true, [true; 3]);
        let line = features.line("MariaDB 11.4.2", "dev");
        assert_eq!(
            line,
            "start-up features: daily deal on, product counters on, browser traces on, OTLP logs on, OTLP metrics on, OTLP traces on; database MariaDB 11.4.2; server dev"
        );
        assert!(!line.contains("daily-secret-value"));
    }

    #[test]
    fn a_blank_daily_deal_secret_counts_as_off() {
        let config = Config {
            daily_deal_secret: "   ".into(),
            ..Config::default()
        };
        assert!(!Features::new(&config, false, [false; 3]).daily_deal);
    }
}
