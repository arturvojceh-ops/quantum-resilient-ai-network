use ndarray::{Array1, Array2, ArrayView1};
use candle_core::{Tensor, Device};
use candle_nn::{Var, Module, Linear};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use tokio::sync::RwLock;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FederatedModel {
    pub id: String,
    pub version: u32,
    pub weights: Vec<f32>,
    pub metadata: ModelMetadata,
    pub privacy_budget: f64,
    pub contributors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMetadata {
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub architecture: String,
    pub accuracy: f64,
    pub loss: f64,
    pub training_samples: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingUpdate {
    pub model_id: String,
    pub client_id: String,
    pub weight_updates: Vec<f32>,
    pub gradients: Vec<f32>,
    pub loss: f64,
    pub accuracy: f64,
    pub privacy_cost: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct FederatedLearner {
    pub model: FederatedModel,
    pub privacy_preserver: PrivacyPreserver,
    pub aggregator: ModelAggregator,
    pub clients: HashMap<String, ClientInfo>,
    pub learning_rate: f32,
    pub round: u32,
}

#[derive(Debug, Clone)]
pub struct ClientInfo {
    pub id: String,
    pub reputation: f64,
    pub data_quality: f64,
    pub last_update: chrono::DateTime<chrono::Utc>,
    pub privacy_level: PrivacyLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PrivacyLevel {
    Low,      // ε = 10.0
    Medium,   // ε = 1.0
    High,     // ε = 0.1
    Maximum,  // ε = 0.01
}

impl FederatedLearner {
    pub fn new(model: FederatedModel, privacy_level: PrivacyLevel) -> Self {
        Self {
            model,
            privacy_preserver: PrivacyPreserver::new(privacy_level),
            aggregator: ModelAggregator::new(),
            clients: HashMap::new(),
            learning_rate: 0.01,
            round: 0,
        }
    }

    pub async fn register_client(&mut self, client_id: String, privacy_level: PrivacyLevel) -> Result<()> {
        let client_info = ClientInfo {
            id: client_id.clone(),
            reputation: 1.0,
            data_quality: 1.0,
            last_update: chrono::Utc::now(),
            privacy_level,
        };
        
        self.clients.insert(client_id, client_info);
        Ok(())
    }

    pub async fn train_round(&mut self) -> Result<Vec<TrainingUpdate>> {
        self.round += 1;
        let mut updates = Vec::new();
        
        for (client_id, client_info) in &self.clients {
            // Simulate local training
            let update = self.simulate_client_training(client_id, client_info).await?;
            updates.push(update);
        }
        
        Ok(updates)
    }

    async fn simulate_client_training(&self, client_id: &str, client_info: &ClientInfo) -> Result<TrainingUpdate> {
        // Simulate local training with differential privacy
        let mut weight_updates = Vec::with_capacity(self.model.weights.len());
        let mut gradients = Vec::with_capacity(self.model.weights.len());
        
        for (i, &weight) in self.model.weights.iter().enumerate() {
            // Simulate gradient computation
            let gradient = self.compute_gradient(weight, i);
            gradients.push(gradient);
            
            // Apply learning rate
            let update = gradient * self.learning_rate;
            weight_updates.push(update);
        }
        
        // Apply differential privacy
        let noisy_updates = self.privacy_preserver.add_noise(&weight_updates)?;
        
        // Compute privacy cost
        let privacy_cost = self.privacy_preserver.compute_privacy_cost(&gradients)?;
        
        // Simulate loss and accuracy
        let loss = self.compute_loss(&gradients);
        let accuracy = self.compute_accuracy(&gradients);
        
        Ok(TrainingUpdate {
            model_id: self.model.id.clone(),
            client_id: client_id.to_string(),
            weight_updates: noisy_updates,
            gradients,
            loss,
            accuracy,
            privacy_cost,
            timestamp: chrono::Utc::now(),
        })
    }

    fn compute_gradient(&self, weight: f32, index: usize) -> f32 {
        // Simulate gradient computation
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Add some randomness to simulate real training
        weight * rng.gen_range(-0.1..0.1) + rng.gen_range(-0.01..0.01)
    }

    fn compute_loss(&self, gradients: &[f32]) -> f64 {
        // Simulate loss computation
        let sum_squares: f32 = gradients.iter().map(|g| g * g).sum();
        (sum_squares / gradients.len() as f32) as f64
    }

    fn compute_accuracy(&self, gradients: &[f32]) -> f64 {
        // Simulate accuracy computation
        let avg_gradient: f32 = gradients.iter().sum::<f32>() / gradients.len() as f32;
        (1.0 / (1.0 + avg_gradient.abs())) as f64
    }

    pub async fn aggregate_updates(&mut self, updates: Vec<TrainingUpdate>) -> Result<()> {
        let aggregated_weights = self.aggregator.aggregate(&updates, &self.clients)?;
        self.model.weights = aggregated_weights;
        self.model.version += 1;
        self.model.metadata.updated_at = chrono::Utc::now();
        
        // Update client reputations
        self.update_client_reputations(&updates).await?;
        
        Ok(())
    }

    async fn update_client_reputations(&mut self, updates: &[TrainingUpdate]) -> Result<()> {
        for update in updates {
            if let Some(client_info) = self.clients.get_mut(&update.client_id) {
                // Update reputation based on contribution quality
                let quality_score = (update.accuracy + (1.0 - update.loss)) / 2.0;
                client_info.reputation = client_info.reputation * 0.9 + quality_score as f64 * 0.1;
                client_info.last_update = update.timestamp;
            }
        }
        
        Ok(())
    }

    pub fn get_model_info(&self) -> &FederatedModel {
        &self.model
    }

    pub fn get_client_count(&self) -> usize {
        self.clients.len()
    }

    pub fn get_average_reputation(&self) -> f64 {
        if self.clients.is_empty() {
            return 0.0;
        }
        
        self.clients.values().map(|c| c.reputation).sum::<f64>() / self.clients.len() as f64
    }
}

pub struct PrivacyPreserver {
    privacy_level: PrivacyLevel,
    epsilon: f64,
    delta: f64,
    sensitivity: f64,
}

impl PrivacyPreserver {
    pub fn new(privacy_level: PrivacyLevel) -> Self {
        let (epsilon, delta) = match privacy_level {
            PrivacyLevel::Low => (10.0, 1e-6),
            PrivacyLevel::Medium => (1.0, 1e-7),
            PrivacyLevel::High => (0.1, 1e-8),
            PrivacyLevel::Maximum => (0.01, 1e-9),
        };
        
        Self {
            privacy_level,
            epsilon,
            delta,
            sensitivity: 1.0,
        }
    }

    pub fn add_noise(&self, data: &[f32]) -> Result<Vec<f32>> {
        let scale = self.sensitivity / self.epsilon;
        let mut noisy_data = Vec::with_capacity(data.len());
        
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        for &value in data {
            // Add Laplace noise for differential privacy
            let noise = self.laplace_noise(scale, &mut rng);
            noisy_data.push(value + noise);
        }
        
        Ok(noisy_data)
    }

    fn laplace_noise(&self, scale: f64, rng: &mut impl rand::Rng) -> f32 {
        use rand_distr::{Laplace, Distribution};
        
        let laplace = Laplace::new(0.0, scale).unwrap();
        laplace.sample(rng) as f32
    }

    pub fn compute_privacy_cost(&self, gradients: &[f32]) -> Result<f64> {
        // Compute privacy cost using advanced composition theorem
        let gradient_norm: f32 = gradients.iter().map(|g| g * g).sum::<f32>().sqrt();
        let cost = (gradient_norm as f64 * self.sensitivity) / self.epsilon;
        
        Ok(cost.min(self.epsilon))
    }

    pub fn check_privacy_budget(&self, current_cost: f64, budget: f64) -> bool {
        current_cost < budget
    }
}

pub struct ModelAggregator {
    aggregation_method: AggregationMethod,
}

#[derive(Debug, Clone)]
pub enum AggregationMethod {
    FederatedAveraging,
    WeightedAveraging,
    TrimmedMean,
    Krum,
    MultiKrum,
}

impl ModelAggregator {
    pub fn new() -> Self {
        Self {
            aggregation_method: AggregationMethod::FederatedAveraging,
        }
    }

    pub fn aggregate(
        &self,
        updates: &[TrainingUpdate],
        clients: &HashMap<String, ClientInfo>
    ) -> Result<Vec<f32>> {
        match self.aggregation_method {
            AggregationMethod::FederatedAveraging => self.federated_averaging(updates),
            AggregationMethod::WeightedAveraging => self.weighted_averaging(updates, clients),
            AggregationMethod::TrimmedMean => self.trimmed_mean(updates),
            AggregationMethod::Krum => self.krum_aggregation(updates),
            AggregationMethod::MultiKrum => self.multi_krum_aggregation(updates),
        }
    }

    fn federated_averaging(&self, updates: &[TrainingUpdate]) -> Result<Vec<f32>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        
        let num_updates = updates.len();
        let mut aggregated_weights = vec![0.0f32; updates[0].weight_updates.len()];
        
        for update in updates {
            for (i, &weight) in update.weight_updates.iter().enumerate() {
                aggregated_weights[i] += weight;
            }
        }
        
        // Average the weights
        for weight in &mut aggregated_weights {
            *weight /= num_updates as f32;
        }
        
        Ok(aggregated_weights)
    }

    fn weighted_averaging(
        &self,
        updates: &[TrainingUpdate],
        clients: &HashMap<String, ClientInfo>
    ) -> Result<Vec<f32>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        
        let mut total_weight = 0.0f64;
        let mut aggregated_weights = vec![0.0f32; updates[0].weight_updates.len()];
        
        for update in updates {
            let client_weight = clients
                .get(&update.client_id)
                .map(|info| info.reputation)
                .unwrap_or(1.0);
            
            total_weight += client_weight;
            
            for (i, &weight) in update.weight_updates.iter().enumerate() {
                aggregated_weights[i] += weight * client_weight as f32;
            }
        }
        
        // Normalize by total weight
        for weight in &mut aggregated_weights {
            *weight /= total_weight as f32;
        }
        
        Ok(aggregated_weights)
    }

    fn trimmed_mean(&self, updates: &[TrainingUpdate]) -> Result<Vec<f32>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        
        let num_updates = updates.len();
        let trim_count = num_updates / 10; // Trim top and bottom 10%
        
        let mut aggregated_weights = vec![0.0f32; updates[0].weight_updates.len()];
        
        for i in 0..updates[0].weight_updates.len() {
            let mut values: Vec<f32> = updates.iter()
                .map(|update| update.weight_updates[i])
                .collect();
            
            values.sort_by(|a, b| a.partial_cmp(b).unwrap());
            
            // Trim extremes
            let trimmed_values = &values[trim_count..num_updates - trim_count];
            let sum: f32 = trimmed_values.iter().sum();
            aggregated_weights[i] = sum / trimmed_values.len() as f32;
        }
        
        Ok(aggregated_weights)
    }

    fn krum_aggregation(&self, updates: &[TrainingUpdate]) -> Result<Vec<f32>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        
        let num_updates = updates.len();
        let num_trim = (num_updates - 2) / 2; // Number of updates to trim
        
        let mut best_score = f64::INFINITY;
        let mut best_update = &updates[0];
        
        for (i, update_i) in updates.iter().enumerate() {
            let mut distances = Vec::new();
            
            for (j, update_j) in updates.iter().enumerate() {
                if i != j {
                    let distance = self.euclidean_distance(&update_i.weight_updates, &update_j.weight_updates);
                    distances.push(distance);
                }
            }
            
            distances.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let score: f64 = distances.iter().take(num_trim).sum();
            
            if score < best_score {
                best_score = score;
                best_update = update_i;
            }
        }
        
        Ok(best_update.weight_updates.clone())
    }

    fn multi_krum_aggregation(&self, updates: &[TrainingUpdate]) -> Result<Vec<f32>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        
        let num_updates = updates.len();
        let num_trim = (num_updates - 2) / 2;
        let num_selected = num_updates - num_trim;
        
        let mut selected_updates = Vec::new();
        let mut used_indices = std::collections::HashSet::new();
        
        for _ in 0..num_selected {
            let mut best_score = f64::INFINITY;
            let mut best_index = 0;
            
            for (i, update_i) in updates.iter().enumerate() {
                if used_indices.contains(&i) {
                    continue;
                }
                
                let mut distances = Vec::new();
                
                for (j, update_j) in updates.iter().enumerate() {
                    if i != j && !used_indices.contains(&j) {
                        let distance = self.euclidean_distance(&update_i.weight_updates, &update_j.weight_updates);
                        distances.push(distance);
                    }
                }
                
                distances.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let score: f64 = distances.iter().take(num_trim).sum();
                
                if score < best_score {
                    best_score = score;
                    best_index = i;
                }
            }
            
            selected_updates.push(updates[best_index].clone());
            used_indices.insert(best_index);
        }
        
        // Average the selected updates
        self.federated_averaging(&selected_updates)
    }

    fn euclidean_distance(&self, vec1: &[f32], vec2: &[f32]) -> f64 {
        vec1.iter()
            .zip(vec2.iter())
            .map(|(a, b)| (a - b).powi(2) as f64)
            .sum::<f64>()
            .sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_federated_learner_creation() {
        let model = FederatedModel {
            id: "test_model".to_string(),
            version: 1,
            weights: vec![0.1, 0.2, 0.3],
            metadata: ModelMetadata {
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
                architecture: "test".to_string(),
                accuracy: 0.95,
                loss: 0.1,
                training_samples: 1000,
            },
            privacy_budget: 10.0,
            contributors: vec![],
        };
        
        let learner = FederatedLearner::new(model, PrivacyLevel::Medium);
        assert_eq!(learner.round, 0);
        assert_eq!(learner.get_client_count(), 0);
    }

    #[test]
    fn test_privacy_preserver() {
        let preserver = PrivacyPreserver::new(PrivacyLevel::High);
        assert_eq!(preserver.epsilon, 0.1);
        
        let data = vec![1.0, 2.0, 3.0];
        let noisy_data = preserver.add_noise(&data).unwrap();
        
        assert_eq!(noisy_data.len(), data.len());
        // Data should be different due to noise
        assert_ne!(noisy_data, data);
    }

    #[test]
    fn test_federated_averaging() {
        let aggregator = ModelAggregator::new();
        
        let updates = vec![
            TrainingUpdate {
                model_id: "test".to_string(),
                client_id: "client1".to_string(),
                weight_updates: vec![1.0, 2.0],
                gradients: vec![0.1, 0.1],
                loss: 0.1,
                accuracy: 0.9,
                privacy_cost: 0.01,
                timestamp: chrono::Utc::now(),
            },
            TrainingUpdate {
                model_id: "test".to_string(),
                client_id: "client2".to_string(),
                weight_updates: vec![3.0, 4.0],
                gradients: vec![0.2, 0.2],
                loss: 0.2,
                accuracy: 0.8,
                privacy_cost: 0.02,
                timestamp: chrono::Utc::now(),
            },
        ];
        
        let aggregated = aggregator.federated_averaging(&updates).unwrap();
        assert_eq!(aggregated, vec![2.0, 3.0]);
    }
}
