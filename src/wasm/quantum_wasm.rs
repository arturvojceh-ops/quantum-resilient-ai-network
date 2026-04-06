use wasm_bindgen::prelude::*;
use js_sys::Uint8Array;
use web_sys::console;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

// Import our quantum crypto module
use crate::quantum::crypto::{QuantumResistantCrypto, QuantumAlgorithm, SecurityLevel};

#[wasm_bindgen]
pub struct QuantumWebAssembly {
    crypto: QuantumResistantCrypto,
    keypair: Option<QuantumKeyPair>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumKeyPair {
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
    pub algorithm: String,
    pub security_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionResult {
    pub ciphertext: Vec<u8>,
    pub algorithm: String,
    pub security_level: u32,
    pub timestamp: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecryptionResult {
    pub plaintext: Vec<u8>,
    pub verification_success: bool,
    pub timestamp: f64,
}

#[wasm_bindgen]
impl QuantumWebAssembly {
    #[wasm_bindgen(constructor)]
    pub fn new(algorithm: String, security_level: String) -> Result<QuantumWebAssembly, JsValue> {
        console::log_1(&"Initializing Quantum WebAssembly".into());
        
        let quantum_algorithm = match algorithm.as_str() {
            "kyber1024" => QuantumAlgorithm::Kyber1024,
            "dilithium5" => QuantumAlgorithm::Dilithium5,
            "falcon1024" => QuantumAlgorithm::Falcon1024,
            "ntru" => QuantumAlgorithm::NTRU,
            "classic_mceliece" => QuantumAlgorithm::ClassicMcEliece,
            _ => return Err(JsValue::from_str("Invalid quantum algorithm")),
        };
        
        let quantum_security_level = match security_level.as_str() {
            "128" => SecurityLevel::Level128,
            "192" => SecurityLevel::Level192,
            "256" => SecurityLevel::Level256,
            _ => return Err(JsValue::from_str("Invalid security level")),
        };
        
        let crypto = QuantumResistantCrypto::new(quantum_algorithm, quantum_security_level);
        
        Ok(QuantumWebAssembly {
            crypto,
            keypair: None,
        })
    }
    
    #[wasm_bindgen(js_name = generateKeyPair)]
    pub fn generate_keypair(&mut self) -> Result<JsValue, JsValue> {
        console::log_1(&"Generating quantum-resistant keypair".into());
        
        match self.crypto.generate_keypair() {
            Ok(keypair) => {
                let wasm_keypair = QuantumKeyPair {
                    public_key: keypair.public_key.clone(),
                    secret_key: keypair.secret_key.clone(),
                    algorithm: format!("{:?}", keypair.algorithm),
                    security_level: format!("{:?}", keypair.security_level),
                };
                
                self.keypair = Some(keypair);
                
                match serde_wasm_bindgen::to_value(&wasm_keypair) {
                    Ok(value) => Ok(value),
                    Err(e) => Err(JsValue::from_str(&format!("Serialization error: {:?}", e))),
                }
            }
            Err(e) => Err(JsValue::from_str(&format!("Key generation failed: {:?}", e))),
        }
    }
    
    #[wasm_bindgen(js_name = encrypt)]
    pub fn encrypt(&self, message: &[u8], public_key: &[u8]) -> Result<JsValue, JsValue> {
        console::log_1(&"Encrypting with quantum-resistant algorithm".into());
        
        match self.crypto.encrypt(message, public_key) {
            Ok(ciphertext) => {
                let result = EncryptionResult {
                    ciphertext,
                    algorithm: format!("{:?}", self.crypto.algorithm),
                    security_level: self.crypto.get_security_strength(),
                    timestamp: js_sys::Date::now(),
                };
                
                match serde_wasm_bindgen::to_value(&result) {
                    Ok(value) => Ok(value),
                    Err(e) => Err(JsValue::from_str(&format!("Serialization error: {:?}", e))),
                }
            }
            Err(e) => Err(JsValue::from_str(&format!("Encryption failed: {:?}", e))),
        }
    }
    
    #[wasm_bindgen(js_name = decrypt)]
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<JsValue, JsValue> {
        console::log_1(&"Decrypting with quantum-resistant algorithm".into());
        
        if let Some(ref keypair) = self.keypair {
            match self.crypto.decrypt(ciphertext, &keypair.secret_key) {
                Ok(plaintext) => {
                    let result = DecryptionResult {
                        plaintext,
                        verification_success: true,
                        timestamp: js_sys::Date::now(),
                    };
                    
                    match serde_wasm_bindgen::to_value(&result) {
                        Ok(value) => Ok(value),
                        Err(e) => Err(JsValue::from_str(&format!("Serialization error: {:?}", e))),
                    }
                }
                Err(e) => Err(JsValue::from_str(&format!("Decryption failed: {:?}", e))),
            }
        } else {
            Err(JsValue::from_str("No keypair available"))
        }
    }
    
    #[wasm_bindgen(js_name = getQuantumSecurityInfo)]
    pub fn get_quantum_security_info(&self) -> Result<JsValue, JsValue> {
        let info = QuantumSecurityInfo {
            algorithm: format!("{:?}", self.crypto.algorithm),
            security_level: self.crypto.get_security_strength(),
            quantum_resistant: self.crypto.verify_quantum_resistance(),
            estimated_quantum_resistance_years: self.crypto.estimate_quantum_resistance_years(),
            timestamp: js_sys::Date::now(),
        };
        
        match serde_wasm_bindgen::to_value(&info) {
            Ok(value) => Ok(value),
            Err(e) => Err(JsValue::from_str(&format!("Serialization error: {:?}", e))),
        }
    }
    
    #[wasm_bindgen(js_name = benchmarkPerformance)]
    pub fn benchmark_performance(&self, iterations: usize) -> Result<JsValue, JsValue> {
        console::log_1(&"Running quantum cryptography benchmark".into());
        
        let mut results = Vec::new();
        
        for i in 0..iterations {
            let start_time = web_sys::window()
                .unwrap()
                .performance()
                .unwrap()
                .now();
            
            // Generate keypair
            let keypair = self.crypto.generate_keypair();
            let keypair_time = web_sys::window()
                .unwrap()
                .performance()
                .unwrap()
                .now();
            
            // Encrypt test message
            let test_message = b"Hello, quantum world!";
            if let Ok(kp) = keypair {
                let encrypted = self.crypto.encrypt(test_message, &kp.public_key);
                let encrypt_time = web_sys::window()
                    .unwrap()
                    .performance()
                    .unwrap()
                    .now();
                
                // Decrypt message
                if let Ok(ct) = encrypted {
                    let _decrypted = self.crypto.decrypt(&ct, &kp.secret_key);
                    let decrypt_time = web_sys::window()
                        .unwrap()
                        .performance()
                        .unwrap()
                        .now();
                    
                    results.push(BenchmarkResult {
                        iteration: i,
                        keypair_generation_ms: keypair_time - start_time,
                        encryption_ms: encrypt_time - keypair_time,
                        decryption_ms: decrypt_time - encrypt_time,
                        total_ms: decrypt_time - start_time,
                    });
                }
            }
        }
        
        match serde_wasm_bindgen::to_value(&results) {
            Ok(value) => Ok(value),
            Err(e) => Err(JsValue::from_str(&format!("Serialization error: {:?}", e))),
        }
    }
    
    #[wasm_bindgen(js_name = testQuantumResistance)]
    pub fn test_quantum_resistance(&self) -> Result<JsValue, JsValue> {
        console::log_1(&"Testing quantum resistance".into());
        
        let test_results = QuantumResistanceTest {
            algorithm: format!("{:?}", self.crypto.algorithm),
            security_level: self.crypto.get_security_strength(),
            nist_compliant: self.crypto.verify_quantum_resistance(),
            estimated_quantum_resistance_years: self.crypto.estimate_quantum_resistance_years(),
            classical_security_bits: self.get_classical_security_bits(),
            quantum_security_bits: self.get_quantum_security_bits(),
            timestamp: js_sys::Date::now(),
        };
        
        match serde_wasm_bindgen::to_value(&test_results) {
            Ok(value) => Ok(value),
            Err(e) => Err(JsValue::from_str(&format!("Serialization error: {:?}", e))),
        }
    }
    
    fn get_classical_security_bits(&self) -> u32 {
        match self.crypto.algorithm {
            QuantumAlgorithm::Kyber1024 => 256,
            QuantumAlgorithm::Dilithium5 => 256,
            QuantumAlgorithm::Falcon1024 => 256,
            QuantumAlgorithm::NTRU => 256,
            QuantumAlgorithm::ClassicMcEliece => 256,
        }
    }
    
    fn get_quantum_security_bits(&self) -> u32 {
        match self.crypto.algorithm {
            QuantumAlgorithm::Kyber1024 => 128,
            QuantumAlgorithm::Dilithium5 => 128,
            QuantumAlgorithm::Falcon1024 => 128,
            QuantumAlgorithm::NTRU => 128,
            QuantumAlgorithm::ClassicMcEliece => 256,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumSecurityInfo {
    pub algorithm: String,
    pub security_level: u32,
    pub quantum_resistant: bool,
    pub estimated_quantum_resistance_years: u32,
    pub timestamp: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub iteration: usize,
    pub keypair_generation_ms: f64,
    pub encryption_ms: f64,
    pub decryption_ms: f64,
    pub total_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumResistanceTest {
    pub algorithm: String,
    pub security_level: u32,
    pub nist_compliant: bool,
    pub estimated_quantum_resistance_years: u32,
    pub classical_security_bits: u32,
    pub quantum_security_bits: u32,
    pub timestamp: f64,
}

// Utility functions for JavaScript integration
#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet_quantum() {
    alert("Quantum-Resistant AI Network WebAssembly initialized!");
}

#[wasm_bindgen]
pub fn get_supported_algorithms() -> JsValue {
    let algorithms = vec![
        "kyber1024".to_string(),
        "dilithium5".to_string(),
        "falcon1024".to_string(),
        "ntru".to_string(),
        "classic_mceliece".to_string(),
    ];
    
    serde_wasm_bindgen::to_value(&algorithms).unwrap()
}

#[wasm_bindgen]
pub fn get_supported_security_levels() -> JsValue {
    let levels = vec![
        "128".to_string(),
        "192".to_string(),
        "256".to_string(),
    ];
    
    serde_wasm_bindgen::to_value(&levels).unwrap()
}

#[wasm_bindgen]
pub fn validate_algorithm_security_combination(algorithm: String, security_level: String) -> bool {
    let valid_combinations = HashMap::from([
        ("kyber1024".to_string(), vec!["128".to_string(), "192".to_string(), "256".to_string()]),
        ("dilithium5".to_string(), vec!["128".to_string(), "192".to_string(), "256".to_string()]),
        ("falcon1024".to_string(), vec!["128".to_string(), "192".to_string(), "256".to_string()]),
        ("ntru".to_string(), vec!["128".to_string(), "192".to_string(), "256".to_string()]),
        ("classic_mceliece".to_string(), vec!["128".to_string(), "192".to_string(), "256".to_string()]),
    ]);
    
    if let Some(levels) = valid_combinations.get(&algorithm) {
        levels.contains(&security_level)
    } else {
        false
    }
}

// Initialize the WebAssembly module
#[wasm_bindgen(start)]
pub fn main() {
    console::log_1(&"Quantum-Resistant AI Network WebAssembly loaded".into());
}
