# LDK Setup Guide

Ghi chú nhanh về cách chạy LDK trong dự án sau khi bỏ mock.

## Trạng thái hiện tại
- ✅ LDK là chế độ mặc định (bật qua feature `ldk`)
- ✅ Tạo invoice BOLT11 (payment hash + secret, ký bằng node key)
- ✅ Lưu invoice in-memory và expose payment status qua API
- ⏳ ChannelManager/PeerManager/Event loop để nhận payment thật
- ⏳ Lưu trữ/persistence dài hạn

## Cách chạy
1) Khởi động Bitcoin regtest:
```bash
docker-compose up -d bitcoin
docker exec -it l402-bitcoin-regtest bitcoin-cli -regtest createwallet default || true
docker exec -it l402-bitcoin-regtest bitcoin-cli -regtest -rpcwallet=default generate 101
```

2) Chuẩn bị biến môi trường (xem `env.example`):
```bash
LDK_NETWORK=regtest
LDK_DATA_DIR=./ldk-data/node-a
BITCOIN_RPC_URL=http://localhost:18443
BITCOIN_RPC_USER=bitcoinuser
BITCOIN_RPC_PASSWORD=bitcoinpass
HOST=127.0.0.1
PORT=3000
L402_PRICE_MSAT=1000
```

3) Build và chạy (LDK luôn bật):
```bash
cargo build --release
set -a; source .env.node-a; set +a
cargo run --release
```

## Test nhanh
```bash
# Lấy invoice
curl -s http://localhost:3000/protected | jq

# Dev: tự đánh dấu đã trả
curl -X POST http://localhost:3000/pay-invoice/<payment_hash>

# Truy cập resource
curl -s "http://localhost:3000/protected?payment_hash=<payment_hash>" | jq
```

## Tiếp theo
- Bổ sung ChannelManager + ChainMonitor + PeerManager để nhận event PaymentReceived
- Kết nối 2 node LDK thực để trả invoice thay vì toggle thủ công
- Thêm persistence cho seed/invoice/state
