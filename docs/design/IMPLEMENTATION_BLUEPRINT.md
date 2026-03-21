# AI Implementation Blueprint: d2client CLI

**Project Name:** `d2client`

**Core Stack:** Rust (Edition 2021), Tokio (Async), Reqwest, Nom, Clap.

**Architectural Pattern:** Hexagonal (Port/Adapter) for multi-protocol support.

---

## 1. Project Initialization & Dependencies

The AI must initialize the project with the following `Cargo.toml` configuration to ensure feature compatibility:

**Ini, TOML**

```toml
[package]
name = "d2client"
version = "0.1.0"
edition = "2021"

[dependencies]
# Async Runtime
tokio = { version = "1.0", features = ["full"] }
async-trait = "0.1"

# CLI & Serialization
clap = { version = "4.0", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Network & Protocol
reqwest = { version = "0.11", features = ["json", "rustls-tls"] }
url = "2.0"

# Parsing & Formatting
nom = "7.1"
colored = "2.0"
atty = "0.2"
regex = "1.0"
```

---

## 2. Shared Data Models (The "Port")

The AI must implement these core types in `src/core/types.rs`. These act as the contract between the Parser and the Drivers.

**Rust**

```rust
use std::collections::HashMap;

pub enum Protocol { HTTP, GRPC, WEBSOCKET }

pub struct D2Request {
    pub name: String,             // From "### @name" or "###"
    pub method: String,           // GET, POST, etc.
    pub url: String,              // Full URL (post-interpolation)
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub protocol: Protocol,
}

pub struct D2Response {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub latency_ms: u128,
}
```

---

## 3. Component Specifications

### 3.1 The Parser (`src/core/parser.rs`)

* **Task:** Parse `.http` files.
* **Logic:** 1. Identify blocks separated by `###`.
  2. Extract `@name` if present.
  3. The first non-comment line is the `Method URL`.
  4. Lines immediately following are `Key: Value` headers.
  5. Everything after the first blank line following the headers is the `Body`.

### 3.2 The Environment Resolver (`src/core/env.rs`)

* **Task:** Replace `{{variable}}` with values from `http-client.env.json`.
* **Constraint:** If a variable is used in the `.http` file but not found in the selected environment, the agent must return a clear error: `Error: Variable '{{apiKey}}' not found in environment 'dev'`.

### 3.3 The Driver Trait (`src/drivers/mod.rs`)

The agent must use an asynchronous trait to allow for future protocol expansion.

**Rust**

```
use async_trait::async_trait;
use crate::core::types::{D2Request, D2Response};

#[async_trait]
pub trait ClientDriver: Send + Sync {
    fn can_handle(&self, protocol: &Protocol) -> bool;
    async fn execute(&self, req: D2Request) -> Result<D2Response, Box<dyn std::error::Error + Send + Sync>>;
}
```

---

## 4. AI Prompting Sequence (Step-by-Step)

Follow this sequence to build the application:

### Step 1: Scaffolding

> "Create a new Rust project `d2client` with the provided `Cargo.toml`. Set up the folder structure: `/src/core`, `/src/drivers`, and `/src/ui`."

### Step 2: Protocol Interface

> "Implement the `D2Request` and `D2Response` structs in `src/core/types.rs`. Implement the `ClientDriver` trait in `src/drivers/mod.rs` using `async-trait`."

### Step 3: HTTP Implementation

> "Implement `HttpDriver` in `src/drivers/http_client.rs`. Use `reqwest` to execute the `D2Request`. Map `reqwest::Response` back to `D2Response`, capturing the status code, headers, and body string."

### Step 4: Logic & CLI

> "Implement the `nom`-based parser for `.http` files and the variable replacement logic. Finally, in `main.rs`, use `clap` to accept a filename and an `--env` argument. Wire the parser to the `HttpDriver` and print the output."

---

## 5. Success Criteria for Agent

1. **No Panics:** The agent must use `Result` for all IO and Network operations.
2. **Standard Output:** The response body must be printed to `stdout` so it can be piped to `jq`.
3. **Metadata:** Status code, headers, and time elapsed must be printed to `stderr` using the `colored` crate (Green for 2xx, Red for 4xx+).
