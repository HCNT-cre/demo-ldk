// ======================================
// Lightning Engine Trait & Implementations
// ======================================
//
// This module defines the LightningEngine trait that abstracts over
// different Lightning implementations. Mock support has been removed;
// the project now expects the LDK feature to be enabled.

#[cfg(feature = "ldk")]
pub mod ldk;

use crate::models::Invoice;
use std::error::Error;

/// Trait for Lightning Network operations
///
/// This trait abstracts over different Lightning implementations.
/// Currently the project only ships the LDK-backed engine.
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

    /// Mark an invoice as paid (used when integrating real payment events
    /// or for dev-only settlement hooks)
    fn mark_invoice_paid(&self, payment_hash: &str) -> Result<(), Box<dyn Error + Send + Sync>>;

    /// Get invoice by payment_hash
    ///
    /// In LDK: Query invoice from channel manager
    fn get_invoice(&self, payment_hash: &str) -> Option<Invoice>;
}
