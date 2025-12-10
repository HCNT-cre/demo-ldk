# LDK API Mapping Guide

Tài liệu này mô tả cách map LDK (Lightning Development Kit) API vào trait `LightningEngine`.

## Cấu trúc Modules

```
src/
├── main.rs              # Entry point, routing
├── models.rs            # Data structures (User, Invoice, etc.)
├── error.rs             # Error types (ApiError)
├── state.rs             # AppState với LightningEngine
├── lightning/
│   ├── mod.rs           # LightningEngine trait definition
│   ├── mock.rs          # Mock implementation (testing)
│   └── ldk.rs           # LDK implementation (production)
└── api/
    ├── mod.rs           # API module exports
    ├── users.rs          # User management handlers
    └── l402.rs           # L402 payment handlers
```

## LightningEngine Trait

Trait này abstract hóa các operations của Lightning Network:

```rust
pub trait LightningEngine: Send + Sync {
    fn create_invoice(&self, amount_msat: u64, description: Option<&str>) -> Result<Invoice, ...>;
    fn is_payment_received(&self, payment_hash: &str) -> bool;
    fn mark_invoice_paid(&self, payment_hash: &str) -> Result<(), ...>;
    fn get_invoice(&self, payment_hash: &str) -> Option<Invoice>;
}
```

## LDK API Mapping

### 1. create_invoice

**Mock Implementation:**
- Tạo UUID, hash SHA256 để tạo payment_hash
- Lưu invoice vào HashMap

**LDK Implementation:**
```rust
use lightning_invoice::{InvoiceBuilder, Currency};

fn create_invoice(&self, amount_msat: u64, description: Option<&str>) -> Result<Invoice, ...> {
    let invoice = InvoiceBuilder::new(Currency::Bitcoin)
        .amount_milli_satoshis(amount_msat)
        .description(description.unwrap_or(""))
        .build()?;
    
    // Extract payment_hash từ invoice
    let payment_hash = invoice.payment_hash();
    
    // Lưu invoice vào store
    // Return Invoice struct với payment_hash và BOLT11 string
}
```

**LDK References:**
- [InvoiceBuilder](https://docs.rs/lightning-invoice/latest/lightning_invoice/struct.InvoiceBuilder.html)
- [Invoice](https://docs.rs/lightning-invoice/latest/lightning_invoice/struct.Invoice.html)

### 2. is_payment_received

**Mock Implementation:**
- Query HashMap để check `invoice.paid`

**LDK Implementation:**
```rust
use lightning::ln::channelmanager::ChannelManager;

fn is_payment_received(&self, payment_hash: &str) -> bool {
    // Query ChannelManager for payment status
    let payments = self.channel_manager.list_payments();
    
    payments.iter().any(|payment| {
        payment.payment_hash.to_string() == payment_hash
            && payment.status == PaymentStatus::Succeeded
    })
}
```

**LDK References:**
- [ChannelManager::list_payments](https://docs.rs/lightning/latest/lightning/ln/channelmanager/struct.ChannelManager.html#method.list_payments)
- [PaymentStatus](https://docs.rs/lightning/latest/lightning/ln/channelmanager/enum.PaymentStatus.html)

### 3. PaymentReceived Event

**LDK Event Handler:**
```rust
use lightning::util::events::{Event, EventHandler};

impl EventHandler for LdkLightningEngine {
    fn handle_event(&self, event: Event) {
        match event {
            Event::PaymentReceived { payment_hash, amount_msat } => {
                // Mark invoice as paid
                self.mark_payment_received(&payment_hash.to_string());
            }
            _ => {}
        }
    }
}
```

**LDK References:**
- [Event::PaymentReceived](https://docs.rs/lightning/latest/lightning/util/events/enum.Event.html#variant.PaymentReceived)
- [EventHandler](https://docs.rs/lightning/latest/lightning/util/events/trait.EventHandler.html)

### 4. get_invoice

**Mock Implementation:**
- Query HashMap by payment_hash

**LDK Implementation:**
```rust
fn get_invoice(&self, payment_hash: &str) -> Option<Invoice> {
    // Query invoice store (có thể là database hoặc in-memory store)
    // Return invoice nếu tìm thấy
    self.invoice_store.get(payment_hash)
}
```

## Implementation Steps

1. **Add LDK dependencies to Cargo.toml:**
```toml
[dependencies]
lightning = { version = "0.0", features = ["std"] }
lightning-invoice = "0.0"
```

2. **Enable LDK feature:**
```toml
[features]
default = []
ldk = []
```

3. **Uncomment ldk module in lightning/mod.rs:**
```rust
#[cfg(feature = "ldk")]
pub mod ldk;
```

4. **Implement LdkLightningEngine:**
   - Initialize ChannelManager
   - Setup EventHandler
   - Implement trait methods

5. **Update main.rs:**
```rust
#[cfg(feature = "ldk")]
use lightning::ldk::LdkLightningEngine;

let lightning: Arc<dyn LightningEngine> = Arc::new(LdkLightningEngine::new());
```

## Testing

Mock implementation cho phép test L402 flow mà không cần LDK node:

```bash
# 1. Request protected resource
curl http://localhost:3000/protected

# Response: 402 Payment Required với invoice_id và payment_hash

# 2. Mark invoice as paid (mock)
curl -X POST http://localhost:3000/pay-invoice/{payment_hash}

# 3. Retry request với payment_hash
curl http://localhost:3000/protected?payment_hash={payment_hash}

# Response: 200 OK với protected resource
```

## References

- [LDK Documentation](https://lightningdevkit.org/)
- [LDK API Reference](https://docs.rs/lightning/)
- [BOLT 11 Invoice Specification](https://github.com/lightning/bolts/blob/master/11-payment-encoding.md)
- [L402 Protocol](https://docs.lightning.engineering/the-lightning-network/l402)

