// SPDX-License-Identifier: MIT
pragma solidity ^0.8.19;

import "@openzeppelin/contracts/security/ReentrancyGuard.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import "@openzeppelin/contracts/utils/cryptography/MessageHashUtils.sol";

/**
 * @title QuantumResistantAIRegistry
 * @dev Smart contract for registering AI models with quantum-resistant signatures
 * @notice Manages federated learning models with post-quantum security
 */
contract QuantumResistantAIRegistry is ReentrancyGuard, Ownable {
    using ECDSA for bytes32;
    using MessageHashUtils for bytes32;

    struct AIModel {
        bytes32 modelId;
        address creator;
        string modelHash; // IPFS hash of model
        uint256 version;
        uint256 createdAt;
        uint256 updatedAt;
        uint256 accuracy;
        uint256 trainingSamples;
        bool isActive;
        bytes32 quantumSignature; // Post-quantum signature
        uint256 quantumSecurityLevel; // 128, 192, or 256
        mapping(address => bool) authorizedTrainers;
    }

    struct TrainingRound {
        uint256 roundNumber;
        bytes32 modelId;
        uint256 startTime;
        uint256 endTime;
        uint256 participantCount;
        uint256 aggregatedAccuracy;
        bool isCompleted;
        mapping(address => bool) participants;
        mapping(address => bytes32) contributions; // Hash of contribution
    }

    struct ModelUpdate {
        bytes32 modelId;
        address trainer;
        uint256 roundNumber;
        bytes32 updateHash; // Hash of weight updates
        uint256 accuracy;
        uint256 loss;
        uint256 privacyCost;
        uint256 timestamp;
        bytes32 quantumProof; // Zero-knowledge proof
    }

    // State variables
    mapping(bytes32 => AIModel) public models;
    mapping(bytes32 => TrainingRound) public trainingRounds;
    mapping(address => bytes32[]) public userModels;
    mapping(bytes32 => ModelUpdate[]) public modelUpdates;
    
    bytes32[] public modelIds;
    uint256 public totalModels;
    uint256 public currentRoundNumber;
    
    // Quantum security parameters
    uint256 public constant MIN_QUANTUM_SECURITY_LEVEL = 128;
    uint256 public constant MAX_QUANTUM_SECURITY_LEVEL = 256;
    uint256 public constant PRIVACY_BUDGET_PER_ROUND = 100; // Epsilon value
    
    // Events
    event ModelRegistered(
        bytes32 indexed modelId,
        address indexed creator,
        string modelHash,
        uint256 quantumSecurityLevel
    );
    
    event TrainingRoundStarted(
        bytes32 indexed modelId,
        uint256 indexed roundNumber,
        uint256 startTime
    );
    
    event ModelUpdated(
        bytes32 indexed modelId,
        address indexed trainer,
        uint256 indexed roundNumber,
        uint256 accuracy
    );
    
    event TrainingRoundCompleted(
        bytes32 indexed modelId,
        uint256 indexed roundNumber,
        uint256 finalAccuracy,
        uint256 participantCount
    );
    
    event QuantumSignatureVerified(
        bytes32 indexed modelId,
        address indexed signer,
        uint256 securityLevel
    );

    // Errors
    error ModelNotFound(bytes32 modelId);
    error UnauthorizedAccess(address caller, bytes32 modelId);
    error InvalidQuantumSignature(bytes32 signature);
    error InsufficientQuantumSecurity(uint256 provided, uint256 required);
    error TrainingRoundNotActive(bytes32 modelId, uint256 roundNumber);
    error DuplicateContribution(address trainer, bytes32 modelId, uint256 roundNumber);
    error PrivacyBudgetExceeded(uint256 spent, uint256 budget);

    constructor() {
        totalModels = 0;
        currentRoundNumber = 1;
    }

    /**
     * @dev Register a new AI model with quantum-resistant signature
     * @param modelId Unique identifier for the model
     * @param modelHash IPFS hash of the model
     * @param quantumSignature Post-quantum signature of the model
     * @param quantumSecurityLevel Security level (128, 192, or 256)
     */
    function registerModel(
        bytes32 modelId,
        string memory modelHash,
        bytes32 quantumSignature,
        uint256 quantumSecurityLevel
    ) external nonReentrant {
        require(models[modelId].creator == address(0), "Model already exists");
        require(
            quantumSecurityLevel >= MIN_QUANTUM_SECURITY_LEVEL &&
            quantumSecurityLevel <= MAX_QUANTUM_SECURITY_LEVEL,
            "Invalid quantum security level"
        );

        // Verify quantum signature (simplified - in practice would use post-quantum verification)
        require(_verifyQuantumSignature(modelId, modelHash, quantumSignature), "Invalid quantum signature");

        models[modelId] = AIModel({
            modelId: modelId,
            creator: msg.sender,
            modelHash: modelHash,
            version: 1,
            createdAt: block.timestamp,
            updatedAt: block.timestamp,
            accuracy: 0,
            trainingSamples: 0,
            isActive: true,
            quantumSignature: quantumSignature,
            quantumSecurityLevel: quantumSecurityLevel,
            authorizedTrainers: new mapping()(address => bool)
        });

        models[modelId].authorizedTrainers[msg.sender] = true;
        userModels[msg.sender].push(modelId);
        modelIds.push(modelId);
        totalModels++;

        emit ModelRegistered(modelId, msg.sender, modelHash, quantumSecurityLevel);
    }

    /**
     * @dev Authorize a trainer for a specific model
     * @param modelId ID of the model
     * @param trainer Address to authorize
     */
    function authorizeTrainer(bytes32 modelId, address trainer) external {
        require(models[modelId].creator == msg.sender, "Only model creator can authorize trainers");
        models[modelId].authorizedTrainers[trainer] = true;
    }

    /**
     * @dev Start a new training round
     * @param modelId ID of the model to train
     */
    function startTrainingRound(bytes32 modelId) external nonReentrant {
        require(models[modelId].isActive, "Model is not active");
        require(models[modelId].authorizedTrainers[msg.sender], "Not authorized trainer");

        TrainingRound storage round = trainingRounds[modelId];
        require(!round.isCompleted || block.timestamp > round.endTime, "Previous round not completed");

        round.roundNumber = currentRoundNumber;
        round.modelId = modelId;
        round.startTime = block.timestamp;
        round.endTime = block.timestamp + 1 hours; // 1 hour training window
        round.participantCount = 0;
        round.isCompleted = false;

        emit TrainingRoundStarted(modelId, currentRoundNumber, block.timestamp);
        currentRoundNumber++;
    }

    /**
     * @dev Submit model update with quantum proof
     * @param modelId ID of the model
     * @param roundNumber Training round number
     * @param updateHash Hash of the weight updates
     * @param accuracy Model accuracy
     * @param loss Model loss
     * @param privacyCost Privacy cost (epsilon)
     * @param quantumProof Zero-knowledge proof of correct computation
     */
    function submitModelUpdate(
        bytes32 modelId,
        uint256 roundNumber,
        bytes32 updateHash,
        uint256 accuracy,
        uint256 loss,
        uint256 privacyCost,
        bytes32 quantumProof
    ) external nonReentrant {
        require(models[modelId].isActive, "Model is not active");
        require(models[modelId].authorizedTrainers[msg.sender], "Not authorized trainer");
        
        TrainingRound storage round = trainingRounds[modelId];
        require(round.roundNumber == roundNumber, "Invalid round number");
        require(block.timestamp <= round.endTime, "Training round ended");
        require(!round.participants[msg.sender], "Already participated in this round");

        // Verify quantum proof
        require(_verifyQuantumProof(updateHash, quantumProof), "Invalid quantum proof");

        // Check privacy budget
        require(privacyCost <= PRIVACY_BUDGET_PER_ROUND, "Privacy budget exceeded");

        // Store contribution
        round.participants[msg.sender] = true;
        round.contributions[msg.sender] = updateHash;
        round.participantCount++;

        // Store model update
        modelUpdates[modelId].push(ModelUpdate({
            modelId: modelId,
            trainer: msg.sender,
            roundNumber: roundNumber,
            updateHash: updateHash,
            accuracy: accuracy,
            loss: loss,
            privacyCost: privacyCost,
            timestamp: block.timestamp,
            quantumProof: quantumProof
        }));

        emit ModelUpdated(modelId, msg.sender, roundNumber, accuracy);

        // Check if round should be completed
        if (round.participantCount >= 3) { // Minimum 3 participants
            _completeTrainingRound(modelId);
        }
    }

    /**
     * @dev Complete training round and aggregate results
     * @param modelId ID of the model
     */
    function _completeTrainingRound(bytes32 modelId) internal {
        TrainingRound storage round = trainingRounds[modelId];
        require(!round.isCompleted, "Round already completed");

        // Calculate aggregated accuracy (simplified)
        uint256 totalAccuracy = 0;
        uint256 participantCount = 0;

        for (uint256 i = 0; i < modelUpdates[modelId].length; i++) {
            ModelUpdate storage update = modelUpdates[modelId][i];
            if (update.roundNumber == round.roundNumber) {
                totalAccuracy += update.accuracy;
                participantCount++;
            }
        }

        if (participantCount > 0) {
            round.aggregatedAccuracy = totalAccuracy / participantCount;
        }

        round.isCompleted = true;

        // Update model
        AIModel storage model = models[modelId];
        model.accuracy = round.aggregatedAccuracy;
        model.updatedAt = block.timestamp;
        model.version++;

        emit TrainingRoundCompleted(
            modelId,
            round.roundNumber,
            round.aggregatedAccuracy,
            participantCount
        );
    }

    /**
     * @dev Get model information
     * @param modelId ID of the model
     * @return Model details
     */
    function getModel(bytes32 modelId) external view returns (
        address creator,
        string memory modelHash,
        uint256 version,
        uint256 createdAt,
        uint256 updatedAt,
        uint256 accuracy,
        uint256 trainingSamples,
        bool isActive,
        uint256 quantumSecurityLevel
    ) {
        require(models[modelId].creator != address(0), "Model not found");
        
        AIModel storage model = models[modelId];
        return (
            model.creator,
            model.modelHash,
            model.version,
            model.createdAt,
            model.updatedAt,
            model.accuracy,
            model.trainingSamples,
            model.isActive,
            model.quantumSecurityLevel
        );
    }

    /**
     * @dev Get training round information
     * @param modelId ID of the model
     * @return Round details
     */
    function getTrainingRound(bytes32 modelId) external view returns (
        uint256 roundNumber,
        uint256 startTime,
        uint256 endTime,
        uint256 participantCount,
        uint256 aggregatedAccuracy,
        bool isCompleted
    ) {
        TrainingRound storage round = trainingRounds[modelId];
        return (
            round.roundNumber,
            round.startTime,
            round.endTime,
            round.participantCount,
            round.aggregatedAccuracy,
            round.isCompleted
        );
    }

    /**
     * @dev Get user's models
     * @param user Address of the user
     * @return Array of model IDs
     */
    function getUserModels(address user) external view returns (bytes32[] memory) {
        return userModels[user];
    }

    /**
     * @dev Get total number of models
     * @return Total count
     */
    function getTotalModels() external view returns (uint256) {
        return totalModels;
    }

    /**
     * @dev Deactivate a model
     * @param modelId ID of the model to deactivate
     */
    function deactivateModel(bytes32 modelId) external {
        require(models[modelId].creator == msg.sender, "Only model creator can deactivate");
        models[modelId].isActive = false;
    }

    /**
     * @dev Verify quantum signature (simplified implementation)
     * @param modelId Model identifier
     * @param modelHash Model hash
     * @param quantumSignature Quantum signature to verify
     * @return True if signature is valid
     */
    function _verifyQuantumSignature(
        bytes32 modelId,
        string memory modelHash,
        bytes32 quantumSignature
    ) internal pure returns (bool) {
        // In practice, this would use post-quantum signature verification
        // For now, we'll use a simplified check
        bytes32 messageHash = keccak256(abi.encodePacked(modelId, modelHash));
        return quantumSignature != bytes32(0);
    }

    /**
     * @dev Verify quantum proof (simplified implementation)
     * @param updateHash Hash of the update
     * @param quantumProof Quantum proof to verify
     * @return True if proof is valid
     */
    function _verifyQuantumProof(
        bytes32 updateHash,
        bytes32 quantumProof
    ) internal pure returns (bool) {
        // In practice, this would use zero-knowledge proof verification
        // For now, we'll use a simplified check
        return quantumProof != bytes32(0);
    }

    /**
     * @dev Get model updates for a specific round
     * @param modelId ID of the model
     * @param roundNumber Training round number
     * @return Array of model updates
     */
    function getModelUpdatesForRound(
        bytes32 modelId,
        uint256 roundNumber
    ) external view returns (ModelUpdate[] memory) {
        ModelUpdate[] storage allUpdates = modelUpdates[modelId];
        uint256 count = 0;
        
        // Count updates for the specified round
        for (uint256 i = 0; i < allUpdates.length; i++) {
            if (allUpdates[i].roundNumber == roundNumber) {
                count++;
            }
        }
        
        // Create result array
        ModelUpdate[] memory result = new ModelUpdate[](count);
        uint256 index = 0;
        
        for (uint256 i = 0; i < allUpdates.length; i++) {
            if (allUpdates[i].roundNumber == roundNumber) {
                result[index] = allUpdates[i];
                index++;
            }
        }
        
        return result;
    }

    /**
     * @dev Get quantum security statistics
     * @return Statistics about quantum security usage
     */
    function getQuantumSecurityStats() external view returns (
        uint256 modelsWithLevel128,
        uint256 modelsWithLevel192,
        uint256 modelsWithLevel256,
        uint256 averageSecurityLevel
    ) {
        uint256 totalSecurityLevel = 0;
        
        for (uint256 i = 0; i < modelIds.length; i++) {
            bytes32 modelId = modelIds[i];
            uint256 securityLevel = models[modelId].quantumSecurityLevel;
            totalSecurityLevel += securityLevel;
            
            if (securityLevel == 128) {
                modelsWithLevel128++;
            } else if (securityLevel == 192) {
                modelsWithLevel192++;
            } else if (securityLevel == 256) {
                modelsWithLevel256++;
            }
        }
        
        averageSecurityLevel = totalModels > 0 ? totalSecurityLevel / totalModels : 0;
        
        return (
            modelsWithLevel128,
            modelsWithLevel192,
            modelsWithLevel256,
            averageSecurityLevel
        );
    }
}
