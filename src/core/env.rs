use std::collections::HashMap;
use regex::Regex;

pub fn resolve_variables(
    text: &str,
    env: &HashMap<String, serde_json::Value>,
    env_name: &str,
) -> Result<String, String> {
    let re = Regex::new(r"\{\{(\w+)\}\}").unwrap();
    let mut result = text.to_string();

    for cap in re.captures_iter(text) {
        let var_name = &cap[1];
        let placeholder = &cap[0];
        match env.get(var_name).and_then(|v| v.as_str()) {
            Some(val) => result = result.replace(placeholder, val),
            None => {
                return Err(format!(
                    "Error: Variable '{{{{{}}}}}' not found in environment '{}'",
                    var_name, env_name
                ))
            }
        }
    }
    Ok(result)
}

pub fn load_env(
    env_file: &str,
    env_name: &str,
) -> Result<HashMap<String, serde_json::Value>, Box<dyn std::error::Error + Send + Sync>> {
    let content = std::fs::read_to_string(env_file)?;
    let mut all: HashMap<String, HashMap<String, serde_json::Value>> =
        serde_json::from_str(&content)?;
    all.remove(env_name)
        .ok_or_else(|| format!("Environment '{}' not found in {}", env_name, env_file).into())
}
