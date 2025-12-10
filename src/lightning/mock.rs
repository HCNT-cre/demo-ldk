// ======================================
// Mock Lightning Engine Implementation
// ======================================
// 
// Mock implementation for testing/development
// In production, this would be replaced with LdkLightningEngine

use crate::lightning::LightningEngine;
use crate::models::Invoice;
use std::{
    collections::HashMap,
    error::Error,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

pub struct MockLightningEngine {
    invoices: Mutex<HashMap<String, Invoice>>, // Key: payment_hash
}

impl MockLightningEngine {
    pub fn new() -> Self {
        Self {
            invoices: Mutex::new(HashMap::new()),
        }
    }

    /// Generate a mock payment_hash (SHA256 of random UUID)
    fn generate_payment_hash() -> String {
        use sha2::{Digest, Sha256};
        let uuid = Uuid::new_v4();
        let random_bytes = uuid.as_bytes();
        let hash = Sha256::digest(random_bytes);
        format!("{:x}", hash)
    }
}

impl LightningEngine for MockLightningEngine {
    fn create_invoice(
        &self,
        amount_msat: u64,
        description: Option<&str>,
    ) -> Result<Invoice, Box<dyn Error + Send + Sync>> {
        let mut lock = self.invoices.lock().expect("invoices lock poisoned");

        let payment_hash = Self::generate_payment_hash();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let invoice = Invoice {
            id: Uuid::new_v4(),
            payment_hash: payment_hash.clone(),
            amount_msat,
            currency: "BTC".to_string(),
            description: description.map(|s| s.to_string()),
            paid: false,
            created_at: now,
        };

        lock.insert(payment_hash, invoice.clone());
        Ok(invoice)
    }

    fn is_payment_received(&self, payment_hash: &str) -> bool {
        let lock = self.invoices.lock().expect("invoices lock poisoned");
        lock.get(payment_hash)
            .map(|inv| inv.paid)
            .unwrap_or(false)
    }

    fn mark_invoice_paid(&self, payment_hash: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut lock = self.invoices.lock().expect("invoices lock poisoned");

        if let Some(inv) = lock.get_mut(payment_hash) {
            inv.paid = true;
            Ok(())
        } else {
            Err(format!("Invoice not found: {}", payment_hash).into())
        }
    }

    fn get_invoice(&self, payment_hash: &str) -> Option<Invoice> {
        let lock = self.invoices.lock().expect("invoices lock poisoned");
        lock.get(payment_hash).cloned()
    }
}

