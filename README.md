# L402 Axum Gateway (LDK Only)

Rust Axum gateway implementing the L402 (HTTP 402 Payment Required) flow with Lightning Development Kit. The mock engine is removed: all builds use LDK and return signed BOLT11 invoices.

## What you get
- L402-protected endpoint that returns a BOLT11 invoice + payment hash
- In-memory invoice tracking (payment hash keyed)
- Bitcoin regtest stack via Docker Compose
- Dev-only `/pay-invoice/{payment_hash}` toggle to settle invoices until full channel events are wired

## Prerequisites
- Rust toolchain
- Docker + Docker Compose

## 1) Start Bitcoin regtest
```bash
docker-compose up -d bitcoin
# optional: tail logs
docker-compose logs -f bitcoin

# create a wallet + generate spendable coins (only needs to be done once)
docker exec -it l402-bitcoin-regtest bitcoin-cli -regtest createwallet default || true
docker exec -it l402-bitcoin-regtest bitcoin-cli -regtest -rpcwallet=default generate 101
```

## 2) Configure environment
Copy the template and create one file per node so ports and data directories are unique:
```bash
cp env.example .env.node-a
cp env.example .env.node-b
```
Important variables:
- `BITCOIN_RPC_URL`, `BITCOIN_RPC_USER`, `BITCOIN_RPC_PASSWORD`: match the regtest node
- `LDK_NETWORK`: `regtest`
- `LDK_DATA_DIR`: separate per node (e.g. `./ldk-data/node-a`, `./ldk-data/node-b`)
- `HOST`/`PORT`: Axum listener
- `L402_PRICE_MSAT`: price for `/protected`
- `RUST_LOG`: set `debug` to see LDK logs

## 3) Build & run two LDK nodes
LDK is enabled by default. Build once:
```bash
cargo build --release
```
Run each node in its own terminal (replace envs as needed):
```bash
# Node A (port 3000)
set -a; source .env.node-a; set +a
cargo run --release

# Node B (port 3001)
set -a; source .env.node-b; set +a
PORT=3001 LDK_DATA_DIR=./ldk-data/node-b cargo run --release
```
Each node prints its public key and the API address on startup.

## 4) L402 flow
From another terminal:
```bash
# Request the protected resource (gets 402 + invoice)
curl -s http://localhost:3000/protected | jq
# => contains payment_hash + bolt11 invoice string

# (dev) mark invoice paid without a Lightning payment
curl -X POST http://localhost:3000/pay-invoice/<payment_hash>

# Retry with payment_hash to access the resource
curl -s "http://localhost:3000/protected?payment_hash=<payment_hash>" | jq
```
To pay for real, use the `invoice` field with a Lightning-capable node (e.g. another LDK/LND node) and wire its payment events into this service.

## Visualize & debug
- Bitcoin: `docker exec -it l402-bitcoin-regtest bitcoin-cli -regtest -rpcwallet=default getblockchaininfo`
- Blocks: `docker exec -it l402-bitcoin-regtest bitcoin-cli -regtest -rpcwallet=default generate 1`
- LDK logs: `RUST_LOG=debug cargo run --release`
- Inspect invoices: `curl -s http://localhost:3000/protected | jq '.invoice'`

## API
- `GET /` → hello
- `POST /users` / `GET /users` / `GET /users/{id}` / `DELETE /users/{id}`
- `GET /protected?payment_hash=<hash>` → 402 with invoice or 200 when paid
- `POST /pay-invoice/{payment_hash}` → dev-only settlement toggle

## Notes
- Mock Lightning has been removed; builds require LDK (`--features ldk` is on by default).
- Invoice status is kept in memory; restart clears history.
