# d2client Technical Guide

This document describes how `d2client` works, how to use it reliably, and how automation agents can operate it safely.

## 1) What d2client is

`d2client` is a CLI HTTP file runner.
It reads a `.http` file, parses one or more request blocks, resolves variables from an environment JSON file, executes each request, and prints results.

## 2) Installation

Clone the repository

```bash
git clone git@github.com:duydo77/d2client.git
cd d2client
```

Install

```bash
cargo install --path .
```

Or build a release binary:

```bash
cargo build --release
```

Binary path:

```bash
./target/release/d2client
```

## 3) CLI Reference

```text
d2client <FILE> [OPTIONS]

Arguments:
  <FILE>  Path to the .http file

Options:
  --env-file <ENV_FILE>  Path to env file (default: http-client.env.json)
  --env <ENV>            Environment name to use
  --name <NAME>          Run only the request with this name
```

### Execution order

- Requests are executed in file order.
- If `--name` is provided, only matching request names are executed.
- If no request matches `--name`, process exits with error.

## 4) `.http` File Format (Implemented Behavior)

A request block starts at a line beginning with `###`.

### Structure

Each block follows this layout:

```
### <name>
[@name <override name>]
METHOD URL
Header-Key: Header-Value
...

<body>
```

Rules for each part:

1. **Name** — text after `###` (trimmed). If the very next line is `@name ...`, that value overrides the inline name.
2. **Method line** — first non-empty, non-comment line (`#...` or `//...`). Must be `METHOD URL` on one line.
3. **Headers** — `Key: Value` lines immediately after the method line, until the first blank line.
4. **Body** — everything after the first blank line following the headers.

### Notes

- Multiple blocks are separated by `###` and executed in file order.
- Protocol is treated as HTTP.

### Example

`sample.http`:

```http
### Get todos
GET https://jsonplaceholder.typicode.com/todos/1
Accept: application/json

### Create todo
POST https://jsonplaceholder.typicode.com/todos
Content-Type: application/json

{
  "title": "Buy milk",
  "completed": false,
  "userId": 1
}
```

### Example output

Run:

```bash
cargo run -- sample.http --name "Get todos"
```

stderr (metadata):

```text
########################## Get todos ##########################

HTTP 200 | 120ms
content-type: application/json; charset=utf-8

```

stdout (body — pipeable to `jq`):

```json
{
  "userId": 1,
  "id": 1,
  "title": "delectus aut autem",
  "completed": false
}
```

## 5) Environment Variables

Environment file format:

```json
{
  "dev": {
    "baseUrl": "https://example.com",
    "apiKey": "dev-key"
  },
  "prod": {
    "baseUrl": "https://api.example.com",
    "apiKey": "prod-key"
  }
}
```

Use variables inside `.http`:

```http
GET {{baseUrl}}/todos/1
Authorization: Bearer {{apiKey}}
```

### Resolution rules

- Variable syntax: `{{variableName}}`
- Resolver regex is `\w+` for variable names (letters, digits, underscore).
- Substitution is applied to:
  - URL
  - Header values
  - Body
- Missing variable causes error and exits.
- Non-string JSON values are treated as missing (resolver expects string values).

## 6) Output

`d2client` splits output streams intentionally:

- **stderr**: separators, status, latency, response headers
- **stdout**: response body only

This enables:

```bash
cargo run -- example/example.http --env-file example/http-client.env.json --env dev | jq .
```

### Status coloring

- 2xx: green
- 3xx: yellow
- 4xx/5xx: red

### Exit behavior

- Exit code `0`: all selected requests executed successfully.
- Exit code `1`: any parsing/runtime/network/environment error.

Common error cases:

- request name not found for `--name`
- environment not found in env file
- variable missing during substitution
- malformed method line
- network/HTTP execution failure

## 7) Current Limitations

- Only HTTP execution is implemented (gRPC/WebSocket are placeholders in type model).
- No built-in assertion language (this is a runner, not a test framework).
- No response-value extraction/chaining between requests.
- Variable names are limited to `\w+` pattern.

## 8) Troubleshooting

### Git shows all files changed after moving repo

If files appear modified with mode-only changes (e.g. `100644 -> 100755`), configure:

```bash
git config core.filemode false
```

This is usually caused by filesystem/mount permission behavior after moving the repository location.

## 9) Internal Architecture (for contributors)

- `src/main.rs`
  - CLI arg parsing and execution orchestration.
- `src/core/parser.rs`
  - `.http` block parsing into request structs.
- `src/core/env.rs`
  - env JSON loading and `{{var}}` substitution.
- `src/drivers/mod.rs`
  - driver trait + registry.
- `src/drivers/http_client.rs`
  - reqwest-based HTTP execution.
- `src/ui/mod.rs`
  - stderr/stdout response presentation.

This separation allows future protocol drivers to be added without changing parser or CLI surface.
