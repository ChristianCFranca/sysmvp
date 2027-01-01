//! Integration tests for the LSP server: spawn the binary and drive it over stdio with JSON-RPC.
//!
//! Run with: `cargo test -p sysmvp --test lsp_integration`

#![allow(clippy::zombie_processes)]

mod integration;
