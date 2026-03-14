mod core;
mod drivers;
mod ui;

use clap::Parser;
use core::{env as env_mod, parser};
use drivers::{http_client::HttpDriver, DriverRegistry};

#[derive(Parser)]
#[command(name = "d2client", about = "HTTP file runner")]
struct Cli {
    /// Path to the .http file
    file: String,

    /// Path to the env file (default: http-client.env.json)
    #[arg(long, default_value = "http-client.env.json")]
    env_file: String,

    /// Environment name to use from the env file
    #[arg(long)]
    env: Option<String>,

    /// Run only the request with this name
    #[arg(long)]
    name: Option<String>,
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cli = Cli::parse();

    let content = std::fs::read_to_string(&cli.file)?;

    // Load env variables if --env is provided
    let env_vars = if let Some(env_name) = &cli.env {
        env_mod::load_env(&cli.env_file, env_name)?
    } else {
        Default::default()
    };

    let mut requests = parser::parse_http_file(&content);

    // Filter by --name if provided
    if let Some(ref name) = cli.name {
        requests.retain(|r| &r.name == name);
        if requests.is_empty() {
            return Err(format!("No request named '{}' found in {}", name, cli.file).into());
        }
    }

    let mut registry = DriverRegistry::new();
    registry.register(Box::new(HttpDriver::new()));

    for mut req in requests {
        // Resolve variables in URL, headers, and body
        let env_name = cli.env.as_deref().unwrap_or("none");

        req.url = env_mod::resolve_variables(&req.url, &env_vars, env_name)?;

        for v in req.headers.values_mut() {
            *v = env_mod::resolve_variables(v, &env_vars, env_name)?;
        }

        if let Some(body) = req.body {
            req.body = Some(env_mod::resolve_variables(&body, &env_vars, env_name)?);
        }

        ui::print_separator(req.name.as_str());

        let protocol = &req.protocol;
        let driver = registry
            .resolve(protocol)
            .ok_or_else(|| format!("No driver found for protocol {:?}", req.protocol))?;

        let response = driver.execute(req).await?;
        ui::print_response(&response);
        eprintln!();
    }

    Ok(())
}
