use std::collections::HashMap;
use std::time::Instant;

use async_trait::async_trait;
use reqwest::Client;

use crate::core::types::{D2Request, D2Response, Protocol};
use crate::drivers::ClientDriver;

pub struct HttpDriver {
    client: Client,
}

impl HttpDriver {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .use_rustls_tls()
                .build()
                .expect("Failed to build HTTP client"),
        }
    }
}

#[async_trait]
impl ClientDriver for HttpDriver {
    fn can_handle(&self, protocol: &Protocol) -> bool {
        matches!(protocol, Protocol::HTTP)
    }

    async fn execute(
        &self,
        req: D2Request,
    ) -> Result<D2Response, Box<dyn std::error::Error + Send + Sync>> {
        let method = reqwest::Method::from_bytes(req.method.as_bytes())?;
        let mut builder = self.client.request(method, &req.url);

        for (k, v) in &req.headers {
            builder = builder.header(k, v);
        }

        if let Some(body) = req.body {
            builder = builder.body(body);
        }

        let start = Instant::now();
        let response = builder.send().await?;
        let latency_ms = start.elapsed().as_millis();

        let status = response.status().as_u16();
        let headers: HashMap<String, String> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body = response.text().await?;

        Ok(D2Response { status, headers, body, latency_ms })
    }
}
