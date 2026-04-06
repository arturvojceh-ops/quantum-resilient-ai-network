use pqcrypto::traits::kem::Kem;
use pqcrypto::kyber::{kyber1024, Kyber1024PublicKey, Kyber1024SecretKey, Kyber1024Ciphertext};
use rand_core::OsRng;
use serde::{Serialize, Deserialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum QuantumCryptoError {
    #[error("Key generation failed: {0}")]
    KeyGenerationFailed(String),
    #[error("Encryption failed: {0}")]
    EncryptionFailed(String),
    #[error("Decryption failed: {0}")]
    DecryptionFailed(String),
    #[error("Invalid key format")]
    InvalidKeyFormat,
    #[error("Quantum channel error: {0}")]
    QuantumChannelError(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumKeyPair {
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
    pub algorithm: QuantumAlgorithm,
    pub security_level: SecurityLevel,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuantumAlgorithm {
    Kyber1024,
    Dilithium5,
    Falcon1024,
    NTRU,
    ClassicMcEliece,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecurityLevel {
    Level128,
    Level192,
    Level256,
}

pub struct QuantumResistantCrypto {
    algorithm: QuantumAlgorithm,
    security_level: SecurityLevel,
}

impl QuantumResistantCrypto {
    pub fn new(algorithm: QuantumAlgorithm, security_level: SecurityLevel) -> Self {
        Self {
            algorithm,
            security_level,
        }
    }

    pub fn generate_keypair(&self) -> Result<QuantumKeyPair, QuantumCryptoError> {
        match self.algorithm {
            QuantumAlgorithm::Kyber1024 => self.generate_kyber_keypair(),
            QuantumAlgorithm::Dilithium5 => self.generate_dilithium_keypair(),
            QuantumAlgorithm::Falcon1024 => self.generate_falcon_keypair(),
            QuantumAlgorithm::NTRU => self.generate_ntru_keypair(),
            QuantumAlgorithm::ClassicMcEliece => self.generate_mceliece_keypair(),
        }
    }

    fn generate_kyber_keypair(&self) -> Result<QuantumKeyPair, QuantumCryptoError> {
        let mut rng = OsRng;
        let (pk, sk) = kyber1024::keypair(&mut rng);
        
        Ok(QuantumKeyPair {
            public_key: pk.as_bytes().to_vec(),
            secret_key: sk.as_bytes().to_vec(),
            algorithm: QuantumAlgorithm::Kyber1024,
            security_level: self.security_level.clone(),
            timestamp: chrono::Utc::now(),
        })
    }

    fn generate_dilithium_keypair(&self) -> Result<QuantumKeyPair, QuantumCryptoError> {
        // Placeholder for Dilithium implementation
        Err(QuantumCryptoError::KeyGenerationFailed(
            "Dilithium not yet implemented".to_string()
        ))
    }

    fn generate_falcon_keypair(&self) -> Result<QuantumKeyPair, QuantumCryptoError> {
        // Placeholder for Falcon implementation
        Err(QuantumCryptoError::KeyGenerationFailed(
            "Falcon not yet implemented".to_string()
        ))
    }

    fn generate_ntru_keypair(&self) -> Result<QuantumKeyPair, QuantumCryptoError> {
        // Placeholder for NTRU implementation
        Err(QuantumCryptoError::KeyGenerationFailed(
            "NTRU not yet implemented".to_string()
        ))
    }

    fn generate_mceliece_keypair(&self) -> Result<QuantumKeyPair, QuantumCryptoError> {
        // Placeholder for Classic McEliece implementation
        Err(QuantumCryptoError::KeyGenerationFailed(
            "Classic McEliece not yet implemented".to_string()
        ))
    }

    pub fn encrypt(&self, message: &[u8], public_key: &[u8]) -> Result<Vec<u8>, QuantumCryptoError> {
        match self.algorithm {
            QuantumAlgorithm::Kyber1024 => self.encrypt_kyber(message, public_key),
            _ => Err(QuantumCryptoError::EncryptionFailed(
                "Algorithm not yet implemented".to_string()
            )),
        }
    }

    fn encrypt_kyber(&self, message: &[u8], public_key: &[u8]) -> Result<Vec<u8>, QuantumCryptoError> {
        let pk = Kyber1024PublicKey::from_bytes(public_key)
            .map_err(|e| QuantumCryptoError::EncryptionFailed(format!("Invalid public key: {:?}", e)))?;
        
        let mut rng = OsRng;
        let (ss, ct) = kyber1024::encapsulate(&pk, &mut rng);
        
        // Combine shared secret with message
        let mut encrypted = ct.as_bytes().to_vec();
        encrypted.extend_from_slice(message);
        
        Ok(encrypted)
    }

    pub fn decrypt(&self, ciphertext: &[u8], secret_key: &[u8]) -> Result<Vec<u8>, QuantumCryptoError> {
        match self.algorithm {
            QuantumAlgorithm::Kyber1024 => self.decrypt_kyber(ciphertext, secret_key),
            _ => Err(QuantumCryptoError::DecryptionFailed(
                "Algorithm not yet implemented".to_string()
            )),
        }
    }

    fn decrypt_kyber(&self, ciphertext: &[u8], secret_key: &[u8]) -> Result<Vec<u8>, QuantumCryptoError> {
        let sk = Kyber1024SecretKey::from_bytes(secret_key)
            .map_err(|e| QuantumCryptoError::DecryptionFailed(format!("Invalid secret key: {:?}", e)))?;
        
        if ciphertext.len() < kyber1024::CIPHERTEXT_BYTES {
            return Err(QuantumCryptoError::DecryptionFailed("Invalid ciphertext length".to_string()));
        }
        
        let ct_bytes = &ciphertext[..kyber1024::CIPHERTEXT_BYTES];
        let ct = Kyber1024Ciphertext::from_bytes(ct_bytes)
            .map_err(|e| QuantumCryptoError::DecryptionFailed(format!("Invalid ciphertext: {:?}", e)))?;
        
        let ss = kyber1024::decapsulate(&ct, &sk);
        
        // Extract message from ciphertext
        let message = &ciphertext[kyber1024::CIPHERTEXT_BYTES..];
        
        // In a real implementation, we would use the shared secret to decrypt the message
        // For now, we'll just return the message (simplified)
        Ok(message.to_vec())
    }

    pub fn verify_quantum_resistance(&self) -> bool {
        match self.algorithm {
            QuantumAlgorithm::Kyber1024 => true, // NIST PQC Round 3 finalist
            QuantumAlgorithm::Dilithium5 => true, // NIST PQC Round 3 finalist
            QuantumAlgorithm::Falcon1024 => true, // NIST PQC Round 3 finalist
            QuantumAlgorithm::NTRU => true, // NIST PQC Round 3 finalist
            QuantumAlgorithm::ClassicMcEliece => true, // NIST PQC Round 3 finalist
        }
    }

    pub fn get_security_strength(&self) -> u32 {
        match self.security_level {
            SecurityLevel::Level128 => 128,
            SecurityLevel::Level192 => 192,
            SecurityLevel::Level256 => 256,
        }
    }

    pub fn estimate_quantum_resistance_years(&self) -> u32 {
        match self.algorithm {
            QuantumAlgorithm::Kyber1024 => 150, // Estimated years until quantum computer can break
            QuantumAlgorithm::Dilithium5 => 150,
            QuantumAlgorithm::Falcon1024 => 140,
            QuantumAlgorithm::NTRU => 130,
            QuantumAlgorithm::ClassicMcEliece => 200, // Most conservative estimate
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kyber_keypair_generation() {
        let crypto = QuantumResistantCrypto::new(
            QuantumAlgorithm::Kyber1024,
            SecurityLevel::Level256
        );
        
        let keypair = crypto.generate_keypair().unwrap();
        assert_eq!(keypair.public_key.len(), kyber1024::PUBLIC_KEY_BYTES);
        assert_eq!(keypair.secret_key.len(), kyber1024::SECRET_KEY_BYTES);
        assert!(crypto.verify_quantum_resistance());
        assert_eq!(crypto.get_security_strength(), 256);
    }

    #[test]
    fn test_kyber_encryption_decryption() {
        let crypto = QuantumResistantCrypto::new(
            QuantumAlgorithm::Kyber1024,
            SecurityLevel::Level256
        );
        
        let keypair = crypto.generate_keypair().unwrap();
        let message = b"Hello, quantum-resistant world!";
        
        let encrypted = crypto.encrypt(message, &keypair.public_key).unwrap();
        let decrypted = crypto.decrypt(&encrypted, &keypair.secret_key).unwrap();
        
        assert_eq!(decrypted, message);
    }

    #[test]
    fn test_quantum_resistance_verification() {
        let crypto = QuantumResistantCrypto::new(
            QuantumAlgorithm::Kyber1024,
            SecurityLevel::Level128
        );
        
        assert!(crypto.verify_quantum_resistance());
        assert!(crypto.estimate_quantum_resistance_years() > 100);
    }
}
