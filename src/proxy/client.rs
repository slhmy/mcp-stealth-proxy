//! Proxy client for upstream connections

use reqwest::Client;
use std::time::Duration;

use crate::utils::config::Config;

#[derive(Clone)]
pub struct ProxyClient {
    client: Client,
    upstream_url: String,
}

impl ProxyClient {
    pub fn new(config: &Config) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            upstream_url: config.upstream_url.clone(),
        }
    }

    pub fn upstream_url(&self) -> &str {
        &self.upstream_url
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}