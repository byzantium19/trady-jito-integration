// ─────────────────────────────────────────────────────────────────────────────
// 1) CLIENT SETUP
//
// CURRENT (verbatim from main) — plain HTTPS JSON-RPC, NO authentication.
// This is precisely the gap we are asking you to close: there is no UUID on
// the request today, so we run at the unauthenticated default of
// 1 req/s per IP per region.
// ─────────────────────────────────────────────────────────────────────────────

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct JitoService {
    http: Client,
    block_engine_url: String,
}

impl JitoService {
    pub fn new(block_engine_url: String) -> Self {
        Self {
            http: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
            block_engine_url,
        }
    }
}

// Constructed once at startup (src/main.rs):
//
//     let jito = Some(Arc::new(JitoService::new(
//         config.jito_block_engine_url.clone(),
//     )));
//
// jito_block_engine_url is currently: htt_s://mainnet.block-engine.jito.wtf

// ─────────────────────────────────────────────────────────────────────────────
// PLANNED, once a UUID is issued — NOT running in production today.
// Marked explicitly so none of it is mistaken for our current behaviour.
// ─────────────────────────────────────────────────────────────────────────────

pub struct JitoServiceAuthed {
    http: Client,
    block_engine_url: String,
}

impl JitoServiceAuthed {
    pub fn new(block_engine_url: String, auth_uuid: Option<String>) -> Result<Self> {
        let mut headers = reqwest::header::HeaderMap::new();

        // The UUID rides as a default header on every request to the block
        // engine, so no call site can forget to attach it.
        if let Some(uuid) = auth_uuid {
            let mut value = reqwest::header::HeaderValue::from_str(&uuid)
                .context("invalid x-jito-auth value")?;
            value.set_sensitive(true); // keep it out of logs and debug output
            headers.insert("x-jito-auth", value);
        }

        Ok(Self {
            http: Client::builder()
                .timeout(Duration::from_secs(10))
                .default_headers(headers)
                .build()
                .context("failed to build jito http client")?,
            block_engine_url,
        })
    }
}
