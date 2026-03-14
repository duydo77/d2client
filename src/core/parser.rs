use std::collections::HashMap;
use crate::core::types::{D2Request, Protocol};

pub fn parse_http_file(content: &str) -> Vec<D2Request> {
    let re = regex::Regex::new(r"###([^\n]*)").unwrap();
    let positions: Vec<(usize, usize, String)> = re
        .captures_iter(content)
        .map(|cap| {
            let m = cap.get(0).unwrap();
            (m.start(), m.end(), cap[1].trim().to_string())
        })
        .collect();

    positions
        .iter()
        .enumerate()
        .filter_map(|(i, (_, body_start, inline_name))| {
            let body_end = positions.get(i + 1).map(|(s, _, _)| *s).unwrap_or(content.len());
            let body = &content[*body_start..body_end];
            if body.trim().is_empty() { return None; }
            parse_block(body, inline_name.clone())
        })
        .collect()
}

fn parse_block(block: &str, inline_name: String) -> Option<D2Request> {
    let mut lines = block.lines().peekable();

    // @name on its own line overrides the inline name from ###
    let name = if lines.peek().map(|l| l.trim().starts_with("@name")).unwrap_or(false) {
        let line = lines.next().unwrap();
        line.trim().strip_prefix("@name").unwrap().trim().to_string()
    } else if !inline_name.is_empty() {
        inline_name
    } else {
        String::new()
    };

    // Skip comment lines
    let method_line = lines
        .by_ref()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("//"))?;

    let mut parts = method_line.splitn(2, ' ');
    let method = parts.next()?.trim().to_uppercase();
    let url = parts.next()?.trim().to_string();

    // Parse headers until blank line
    let mut headers = HashMap::new();
    let mut body_lines: Vec<&str> = Vec::new();
    let mut in_body = false;

    for line in lines {
        if in_body {
            body_lines.push(line);
        } else if line.trim().is_empty() {
            in_body = true;
        } else if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_string(), v.trim().to_string());
        }
    }

    let body = if body_lines.is_empty() {
        None
    } else {
        Some(body_lines.join("\n").trim().to_string())
    };

    Some(D2Request {
        name,
        method,
        url,
        headers,
        body,
        protocol: Protocol::HTTP,
    })
}
