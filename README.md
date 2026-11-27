# MiniServer

MiniServer is a simple HTTP server written in Rust. It registers HTML files at specific routes and can serve entire directories as static files.

## Technologies

- **Axum 0.8.9**: creates the router, registers files, and starts the HTTP server.
- **Tokio 1.54.1**: provides the asynchronous runtime, TCP listener, and networking operations.
- **Tower HTTP 0.7.1**: provides `ServeFile` and `ServeDir`, used by Axum to serve files and directories.
- **Tower**: is part of the middleware and service foundation used by the Axum/Tower HTTP ecosystem.
- **Serde/Serde JSON**: read the JSON configuration file and convert it into the `ServerConfig` model.

## Installation

### 1. Install Rust

On Windows, install Rust through rustup:

```powershell
winget install -e --id Rustlang.Rustup
```

Restart the terminal and verify the installation:

```powershell
rustc --version
cargo --version
```

The project uses Rust edition `2024`. Update Rust when necessary:

```powershell
rustup update
```

### 2. Get the Project

```powershell
git clone <REPOSITORY_URL>
cd miniserver
```

Run the commands below from the directory containing `Cargo.toml`.

## Building

To compile in development mode:

```powershell
cargo build
```

The executable will be created at `target/debug/miniserver.exe`.

To generate an optimized build:

```powershell
cargo build --release
```

The executable will be created at `target/release/miniserver.exe`.

## Running

By default, the program looks for `config.json` in the current directory:

```powershell
cargo run
```

Alternatively, explicitly provide the path to another configuration file:

```powershell
cargo run -- ..\config.example.json
```

When running the compiled executable directly:

```powershell
.\target\release\miniserver.exe ..\config.example.json
```

The program uses:

- `config.json` when no configuration file argument is provided.
- The first argument as the configuration file path, for example `..\config.example.json`.

After startup, open the address shown in the terminal. With the example configuration, the URL is `http://127.0.0.1:8000/`.

## Route Configuration

Create a JSON file, such as `config.json`, at the project root:

```json
{
  "host": "127.0.0.1",
  "port": 8000,
  "routes": {
    "/": "../index.html",
    "/sobre": "../sobre.html"
  },
  "static": {
    "/static": "../static"
  }
}
```

### JSON Fields

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `host` | string | No | Network address on which the server listens. When omitted, uses `0.0.0.0`. |
| `port` | integer | No | TCP port. When omitted, uses `5000`. |
| `routes` | object | Yes | Maps HTTP paths to individual files. |
| `static` | object | No | Maps HTTP prefixes to directories served by `ServeDir`. |

In `routes`, the key is the URL path and the value is the file path:

```json
"routes": {
  "/": "index.html",
  "/contato": "paginas/contato.html"
}
```

Examples:

- `/` serves the file defined as the value of the `/` key.
- `/contato` serves the file defined as the value of the `/contato` key.

In `static`, the key is the URL prefix and the value is the directory:

```json
"static": {
  "/static": "assets"
}
```

With this configuration, a request such as `/static/css/style.css` looks for `assets/css/style.css`.

Paths in `routes` and `static` are resolved by the system relative to the process's current working directory. JSON, HTML, and static directories can also be specified using absolute paths.

## Requirements and Notes

- `routes` has no default value and must exist in the JSON.
- `host` and `port` can be omitted individually.
- `static` can be omitted.
- The port must fit in a `usize`, but it must be used as a valid TCP port, normally between `1` and `65535`.
- If the configuration file does not exist or is not valid JSON, the server exits with an error message.
- If the address formed by `host` and `port` cannot be bound, the server also exits.
- At startup, the terminal prints all registered routes and directories.