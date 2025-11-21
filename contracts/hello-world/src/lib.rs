#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, Bytes, symbol_short};

const SIG_BOX: Symbol = symbol_short!("SIGBOX");

#[contracttype]
#[derive(Clone)]
pub struct SignatureRecord {
    pub record_id: u64,
    pub document_hash: Bytes,
    pub signer: Symbol,
    pub timestamp: u64,
    pub verified: bool,
}

#[contract]
pub struct CryptoSignatureBox;

#[contractimpl]
impl CryptoSignatureBox {
    // Store a new signature record with document hash
    pub fn store_signature(env: Env, record_id: u64, document_hash: Bytes, signer: Symbol) {
        let timestamp = env.ledger().timestamp();
        let record = SignatureRecord {
            record_id,
            document_hash,
            signer,
            timestamp,
            verified: false,
        };
        env.storage().instance().set(&record_id, &record);
    }

    // Verify a signature record
    pub fn verify_signature(env: Env, record_id: u64) -> bool {
        let mut record: SignatureRecord = env.storage().instance().get(&record_id).unwrap();
        record.verified = true;
        env.storage().instance().set(&record_id, &record);
        true
    }

    // Check if a signature is verified
    pub fn is_verified(env: Env, record_id: u64) -> bool {
        let record: Option<SignatureRecord> = env.storage().instance().get(&record_id);
        match record {
            Some(r) => r.verified,
            None => false,
        }
    }

    // Retrieve signature record details
    pub fn get_signature_record(env: Env, record_id: u64) -> Option<SignatureRecord> {
        env.storage().instance().get(&record_id)
    }
}
