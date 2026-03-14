pub mod http_client;

use async_trait::async_trait;
use crate::core::types::{D2Request, D2Response, Protocol};

#[async_trait]
pub trait ClientDriver: Send + Sync {
    fn can_handle(&self, protocol: &Protocol) -> bool;
    async fn execute(
        &self,
        req: D2Request,
    ) -> Result<D2Response, Box<dyn std::error::Error + Send + Sync>>;
}

pub struct DriverRegistry {
    drivers: Vec<Box<dyn ClientDriver>>,
}

impl DriverRegistry {
    pub fn new() -> Self {
        Self { drivers: vec![] }
    }

    pub fn register(&mut self, driver: Box<dyn ClientDriver>) {
        self.drivers.push(driver);
    }

    pub fn resolve(&self, protocol: &Protocol) -> Option<&dyn ClientDriver> {
        self.drivers
            .iter()
            .find(|d| d.can_handle(protocol))
            .map(|d| d.as_ref())
    }
}
