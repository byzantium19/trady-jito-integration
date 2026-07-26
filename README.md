# Trady — Jito Block Engine integration snippets

Submitted in support of a Block Engine access / rate-limit request.

## Project

**Trady** (trady.xyz) is a retail Solana + EVM trading platform. Users buy and
sell SPL tokens through our UI; our Rust service `trady-execution` builds,
signs and submits the swap.

We are **not an arbitrage searcher**. Every bundle we send contains a
**single transaction — one user's trade** — tipped so the trade (very often an
exit) actually lands. Venues: pump.fun, PumpSwap, Raydium, Meteora, Orca.

Volume today is modest (tens of Solana swaps per hour) and growing.

## Please note: we are an HTTP JSON-RPC user, not yet a gRPC user

We submit over **HTTP JSON-RPC** (`POST /api/v1/bundles`) using `reqwest`.
We do not currently have a gRPC searcher client, so we have **no gRPC auth
code to show** — we would rather tell you that than send code we do not run.

`tonic` / `prost` do appear in our `Cargo.toml`, but only for *our own*
internal `execution.proto` service, not for the Block Engine.

**If a UUID can be issued for the REST endpoints** (`x-jito-auth` header or
`?uuid=`), that is all we need. **If gRPC is required** for whitelisting,
please say so and we will implement the searcher client.

## Snippets

| file | what it shows |
|---|---|
| [`01-client-setup.rs`](./01-client-setup.rs) | client construction + where auth attaches |
| [`02-send-bundle.rs`](./02-send-bundle.rs) | `sendBundle` + `getBundleStatuses` |

`02-send-bundle.rs` and the "current" half of `01-client-setup.rs` are
**verbatim** from our `main` branch. The authenticated client in
`01-client-setup.rs` is clearly marked as planned, not running.

## The problem we are hitting

- **18% bundle land rate** (6 of 34 submissions in a sampled window).
- Re-offers return `-32097 Rate limit exceeded. Limit: 1 per second for txn requests.`
- All our traffic egresses from a **single NAT address**, so the entire fleet
  shares one 1 req/s bucket per region.
- Tips are not the cause — a representative failing bundle carried a
  **3,170,042 lamport tip**, passed simulation, and still never landed.

We would also like to fan out across `frankfurt` / `amsterdam` / `london` /
`ny` / `slc` rather than the single global alias we use today.
