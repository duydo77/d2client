# d2client

A CLI HTTP file runner — execute `.http` files directly from the terminal.

## Quick Run

```bash
# basic run
cargo run -- <file.http>
Ex: cargo run -- example/example.http

# with environment
cargo run -- <file.http> --env-file http-client.env.json --env dev
Ex: cargo run -- example/example.http --env-file example/http-client.env.json --env dev

# run a specific named request
cargo run -- <file.http> --name "Get todos"
Ex: cargo run -- example/example.http --name "Get todos"
```

## Build

```bash
cargo build --release
# binary at: ./target/release/d2client
```

## Install

```bash
cargo install --path .
```

## Usage

```
d2client <FILE> [OPTIONS]

Arguments:
  <FILE>  Path to the .http file

Options:
  --env-file <ENV_FILE>  Path to env file [default: http-client.env.json]
  --env <ENV>            Environment name to use
  --name <NAME>          Run only the request with this name
```

### .http file format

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

### Environment file (`http-client.env.json`)

```json
{
  "dev": {
    "baseUrl": "https://example.com",
    "apiKey": "dev-key"
  }
}
```

Use variables in `.http` files with `{{variableName}}` syntax:

```http
GET {{baseUrl}}/todos/1
Authorization: Bearer {{apiKey}}
```
