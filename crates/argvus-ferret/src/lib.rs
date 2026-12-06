//! Shared domain and conversation storage for ARGVUS Ferret.

mod history;

pub use history::{
  Benchmark, Conversation, History, Message, Mode, Permission, Role, Summary, ToolCall,
};

use std::net::SocketAddr;

/// The supported default Ollama endpoint.
pub const OLLAMA_ENDPOINT: &str = "127.0.0.1:11434";

/// Parse a numeric loopback endpoint without DNS, proxies, or URL credentials.
pub fn loopback_endpoint(address: &str) -> Option<SocketAddr> {
  let address: SocketAddr = address.parse().ok()?;
  (address.ip().is_loopback() && address.port() != 0).then_some(address)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn endpoint_accepts_only_numeric_loopback_addresses() {
    assert!(loopback_endpoint(OLLAMA_ENDPOINT).is_some());
    assert!(loopback_endpoint("[::1]:11434").is_some());
    for address in [
      "0.0.0.0:11434",
      "192.168.1.1:11434",
      "localhost:11434",
      "127.0.0.1:0",
    ] {
      assert!(loopback_endpoint(address).is_none(), "{address}");
    }
  }
}

pub mod agent;
pub mod benchmark;
pub mod catalog;
pub mod checkpoint;
pub mod compact;
pub mod context;
pub mod gguf;
pub mod inference;
pub mod markdown;
pub mod mcp;
pub mod model_size;
pub mod reasoning;
pub mod settings;
pub mod workspace;
