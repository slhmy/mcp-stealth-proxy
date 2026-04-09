# MCP Stealth Proxy

A stealth proxy server for MCP (Model Context Protocol) that provides transparent forwarding with OpenAI API compatibility.

## Features

- Full MCP protocol support
- OpenAI API compatible endpoints
- SSE streaming support
- High-performance async I/O with Tokio

## Project Structure

```
src/
├── handlers/    # HTTP request handlers
├── proxy/       # Proxy logic and forwarding
├── mcp/         # MCP protocol implementation
└── utils/       # Utility functions
```

## Dependencies

- **tokio** - Async runtime
- **axum** - Web framework
- **serde_json / simd-json** - JSON processing
- **reqwest** - HTTP client
- **futures-util** - Stream processing
- **memchr** - Byte matching
- **tower / tower-http** - Middleware

## Usage

```bash
# Build
cargo build --release

# Run
cargo run --release
```

## License

MIT