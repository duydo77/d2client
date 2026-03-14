use std::collections::HashMap;

#[derive(Debug)]
#[allow(dead_code)]
pub enum Protocol {
    HTTP,
        GRPC,
    WEBSOCKET,
}

#[derive(Debug)]
pub struct D2Request {
    pub name: String,
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    #[allow(dead_code)]
    pub protocol: Protocol,
}

#[derive(Debug)]
pub struct D2Response {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub latency_ms: u128,
}
