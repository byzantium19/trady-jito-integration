// ─────────────────────────────────────────────────────────────────────────────
// 2) BUNDLE SUBMISSION — verbatim from main.
//
// Every bundle we send contains exactly ONE transaction: a single user's swap,
// carrying a SystemProgram transfer to a Jito tip account.
//
// The tip account is deliberately promoted OUT of the address lookup table
// into the static keys, because bundle validation only scans static keys —
// otherwise submission fails with
// "-32602 Bundles must write lock at least one tip account".
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
struct BundleRequest {
    jsonrpc: &'static str,
    id: u32,
    method: &'static str,
    params: Vec<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct BundleResponse {
    result: Option<String>,
    error: Option<BundleError>,
}

#[derive(Debug, Deserialize)]
struct BundleError {
    code: i32,
    message: String,
}

impl JitoService {
    /// Submit a bundle of base58-encoded signed transactions to the Jito block
    /// engine. Returns the bundle UUID on success.
    pub async fn send_bundle(&self, signed_txs_base58: Vec<String>) -> Result<String> {
        let body = BundleRequest {
            jsonrpc: "2.0",
            id: 1,
            method: "sendBundle",
            params: vec![signed_txs_base58],
        };

        let url = format!("{}/api/v1/bundles", self.block_engine_url);
        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("jito http send failed")?;

        let parsed: BundleResponse = resp.json().await.context("jito response parse failed")?;

        if let Some(err) = parsed.error {
            JITO_BUNDLE_REJECTED.inc();
            anyhow::bail!("jito bundle rejected ({}): {}", err.code, err.message);
        }

        parsed.result.context("jito empty result")
    }

    /// Whether a previously-submitted bundle actually LANDED on-chain.
    ///
    /// `sendBundle` returning a bundle id only means the block engine accepted
    /// it into the auction — acceptance is not inclusion, and a bundle that
    /// loses simply never lands. Without this distinction there is no way to
    /// tell a tip that bought inclusion from one that bought nothing.
    ///
    /// `Ok(true)` = landed, `Ok(false)` = known to the engine but not landed
    /// (or not yet), `Err` = could not be determined.
    pub async fn bundle_landed(&self, bundle_id: &str) -> Result<bool> {
        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getBundleStatuses",
            "params": [[bundle_id]],
        });

        let url = format!("{}/api/v1/bundles", self.block_engine_url);
        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("jito bundle-status http send failed")?;

        let parsed: serde_json::Value = resp
            .json()
            .await
            .context("jito bundle-status parse failed")?;

        if let Some(err) = parsed.get("error") {
            anyhow::bail!("jito getBundleStatuses error: {err}");
        }

        // result.value[0] is null until the engine knows the bundle; once it
        // does, `confirmation_status` reaches "confirmed"/"finalized" only for
        // a bundle that made it into a block.
        let status = parsed
            .pointer("/result/value/0/confirmation_status")
            .and_then(|v| v.as_str())
            .unwrap_or_default();

        Ok(matches!(status, "confirmed" | "finalized"))
    }
}
