// ======================================
// Bitcoin RPC Client
// ======================================
// Connects to Bitcoin node via RPC for LDK integration
// Used for blockchain sync and transaction broadcasting

use bitcoincore_rpc::{bitcoin as rpc_bitcoin, Auth, Client, RpcApi};
use std::{env, error::Error};

/// Bitcoin RPC client for connecting to regtest/testnet/mainnet nodes
pub struct BitcoinRpcClient {
    pub client: Client,
}

#[allow(dead_code)]
impl BitcoinRpcClient {
    /// Create new Bitcoin RPC client from environment variables
    pub fn new_from_env() -> Result<Self, Box<dyn Error + Send + Sync>> {
        let rpc_url =
            env::var("BITCOIN_RPC_URL").unwrap_or_else(|_| "http://localhost:18443".to_string());
        let rpc_user = env::var("BITCOIN_RPC_USER").unwrap_or_else(|_| "bitcoinuser".to_string());
        let rpc_password =
            env::var("BITCOIN_RPC_PASSWORD").unwrap_or_else(|_| "bitcoinpass".to_string());

        Self::new(&rpc_url, &rpc_user, &rpc_password)
    }

    /// Create new Bitcoin RPC client with explicit parameters
    pub fn new(
        rpc_url: &str,
        rpc_user: &str,
        rpc_password: &str,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let auth = Auth::UserPass(rpc_user.to_string(), rpc_password.to_string());
        let client = Client::new(rpc_url, auth)?;

        Ok(Self { client })
    }

    /// Test connection to Bitcoin node
    pub fn test_connection(&self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let _info = self.client.get_blockchain_info()?;
        Ok(())
    }

    /// Get blockchain info
    pub fn get_blockchain_info(
        &self,
    ) -> Result<bitcoincore_rpc::json::GetBlockchainInfoResult, Box<dyn Error + Send + Sync>> {
        Ok(self.client.get_blockchain_info()?)
    }

    /// Get current block count
    pub fn get_block_count(&self) -> Result<u64, Box<dyn Error + Send + Sync>> {
        Ok(self.client.get_block_count()?)
    }

    /// Generate new address
    pub fn get_new_address(&self) -> Result<rpc_bitcoin::Address, Box<dyn Error + Send + Sync>> {
        // RPC returns an unchecked address; mark it checked for regtest use.
        let addr: rpc_bitcoin::Address<rpc_bitcoin::address::NetworkUnchecked> =
            self.client.get_new_address(None, None)?;
        let checked: rpc_bitcoin::Address = addr.assume_checked();
        Ok(checked)
    }

    /// Generate blocks (regtest only)
    pub fn generate_blocks(
        &self,
        n: u64,
    ) -> Result<Vec<rpc_bitcoin::BlockHash>, Box<dyn Error + Send + Sync>> {
        let address = self.get_new_address()?;
        Ok(self.client.generate_to_address(n, &address)?)
    }

    /// Get raw transaction
    pub fn get_raw_transaction(
        &self,
        txid: &rpc_bitcoin::Txid,
    ) -> Result<rpc_bitcoin::Transaction, Box<dyn Error + Send + Sync>> {
        Ok(self.client.get_raw_transaction(txid, None)?)
    }

    /// Send raw transaction
    pub fn send_raw_transaction(
        &self,
        tx: &rpc_bitcoin::Transaction,
    ) -> Result<rpc_bitcoin::Txid, Box<dyn Error + Send + Sync>> {
        Ok(self.client.send_raw_transaction(tx)?)
    }

    /// Get network info
    pub fn get_network_info(
        &self,
    ) -> Result<bitcoincore_rpc::json::GetNetworkInfoResult, Box<dyn Error + Send + Sync>> {
        Ok(self.client.get_network_info()?)
    }

    /// Get wallet info (if wallet loaded)
    pub fn get_wallet_info(
        &self,
    ) -> Result<bitcoincore_rpc::json::GetWalletInfoResult, Box<dyn Error + Send + Sync>> {
        Ok(self.client.get_wallet_info()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Requires Bitcoin node running
    fn test_connection() {
        let client = BitcoinRpcClient::new("http://localhost:18443", "bitcoinuser", "bitcoinpass");
        assert!(client.is_ok());
    }
}
