# Security Policy — Agni Lekh

**Agni Lekh by AgneaxOS** is built with memory safety and strict sandboxing principles.

## 1. Memory-Safe Rust Codebase
- The entire Agni Lekh workspace forbids unsafe Rust (`unsafe_code = "forbid"` in `Cargo.toml`).
- All document parsers (`.docx`, `.doc`, `.odt`, `.rtf`, `.html`, `.md`, `.pdf`) and image decoders run in safe Rust with bounds and size checks to guard against malformed files.

## 2. Local Control & Automation Safety
- The optional `--control <port>` server binds only to `127.0.0.1` (localhost) and requires per-session authentication using a 64-hex-digit token.
- The MCP automation server (`agni-lekh-cli mcp`) requires explicit `--automation-read-root` and `--automation-write-root` directories and refuses file access outside those boundaries.

## 3. Reporting a Vulnerability
If you find a security bug in Agni Lekh, please report it directly to the AgneaxOS maintainers with reproduction steps rather than publishing exploit details in public.
