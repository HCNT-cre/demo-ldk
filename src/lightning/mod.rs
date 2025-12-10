// ======================================
// Lightning Engine Trait & Implementations
// ======================================
// 
// This module defines the LightningEngine trait that abstracts over
// different Lightning implementations (Mock, LDK, etc.)
//
// LDK API Mapping:
// - create_invoice: Maps to LDK's InvoiceBuilder::new()
//   - Returns invoice with payment_hash (SHA256 of preimage)
//   - BOLT11 invoice string for payment
// - payment_received: Maps to LDK's PaymentReceived event
//   - Contains payment_hash and preimage
//   - Emitted when payment is successfully received
// - is_payment_received: Check if payment_hash has been paid
//   - Query invoice status from LDK's channel manager

pub mod mock;
// #[cfg(feature = "ldk")]
// pub mod ldk; // Uncomment when LDK feature is enabled

use crate::models::Invoice;
use std::error::Error;

/// Trait for Lightning Network operations
/// 
/// This trait abstracts over different Lightning implementations:
/// - MockLightningEngine: For testing/development
/// - LdkLightningEngine: For production with LDK
pub trait LightningEngine: Send + Sync {
    /// Create a new invoice
    /// 
    /// In LDK: Uses InvoiceBuilder to create BOLT11 invoice
    /// Returns invoice with payment_hash (SHA256 of preimage)
    /// 
    /// Args:
    /// - amount_msat: Amount in millisatoshis
    /// - description: Optional invoice description
    /// 
    /// Returns: Invoice with payment_hash and BOLT11 string
    fn create_invoice(
        &self,
        amount_msat: u64,
        description: Option<&str>,
    ) -> Result<Invoice, Box<dyn Error + Send + Sync>>;

    /// Check if a payment has been received for a given payment_hash
    /// 
    /// In LDK: Queries channel manager for payment status
    /// 
    /// Args:
    /// - payment_hash: SHA256 hash of the preimage
    /// 
    /// Returns: true if payment received, false otherwise
    fn is_payment_received(&self, payment_hash: &str) -> bool;

    /// Mark an invoice as paid (for mock/testing)
    /// 
    /// In LDK: This is handled automatically via PaymentReceived events
    /// This method is mainly for mock implementations
    fn mark_invoice_paid(&self, payment_hash: &str) -> Result<(), Box<dyn Error + Send + Sync>>;

    /// Get invoice by payment_hash
    /// 
    /// In LDK: Query invoice from channel manager
    fn get_invoice(&self, payment_hash: &str) -> Option<Invoice>;
}

