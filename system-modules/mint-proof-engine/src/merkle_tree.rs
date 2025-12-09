use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::collections::HashMap;

/// Merkle tree for mint event history
/// Provides cryptographic proof that a mint is part of the canonical mint sequence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintMerkleTree {
    /// All leaf hashes (one per mint event)
    pub leaves: Vec<String>,
    
    /// Tree levels (level 0 = leaves, level n = root)
    pub levels: Vec<Vec<String>>,
    
    /// Root hash
    pub root: String,
    
    /// Total mints in tree
    pub size: u64,
}

impl MintMerkleTree {
    /// Create new empty tree
    pub fn new() -> Self {
        Self {
            leaves: vec![],
            levels: vec![],
            root: String::new(),
            size: 0,
        }
    }
    
    /// Add mint event to tree
    pub fn add_mint(&mut self, mint_hash: String) {
        self.leaves.push(mint_hash);
        self.size += 1;
        self.rebuild_tree();
    }
    
    /// Rebuild entire tree from leaves
    fn rebuild_tree(&mut self) {
        if self.leaves.is_empty() {
            self.root = String::new();
            self.levels = vec![];
            return;
        }
        
        self.levels = vec![];
        self.levels.push(self.leaves.clone());
        
        let mut current_level = self.leaves.clone();
        
        while current_level.len() > 1 {
            let mut next_level = vec![];
            
            for chunk in current_level.chunks(2) {
                let hash = if chunk.len() == 2 {
                    self.hash_pair(&chunk[0], &chunk[1])
                } else {
                    // Odd node, hash with itself
                    self.hash_pair(&chunk[0], &chunk[0])
                };
                next_level.push(hash);
            }
            
            self.levels.push(next_level.clone());
            current_level = next_level;
        }
        
        self.root = current_level[0].clone();
    }
    
    /// Hash two nodes together
    fn hash_pair(&self, left: &str, right: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(left.as_bytes());
        hasher.update(right.as_bytes());
        hex::encode(hasher.finalize())
    }
    
    /// Generate Merkle proof for a mint at given index
    pub fn generate_proof(&self, index: usize) -> Option<MerkleProof> {
        if index >= self.leaves.len() {
            return None;
        }
        
        let leaf_hash = self.leaves[index].clone();
        let mut proof_path = vec![];
        let mut current_index = index;
        
        for level in 0..self.levels.len() - 1 {
            let sibling_index = if current_index % 2 == 0 {
                current_index + 1
            } else {
                current_index - 1
            };
            
            // Get sibling hash
            if sibling_index < self.levels[level].len() {
                proof_path.push(self.levels[level][sibling_index].clone());
            } else {
                // Odd number of nodes, use same hash
                proof_path.push(self.levels[level][current_index].clone());
            }
            
            current_index /= 2;
        }
        
        Some(MerkleProof {
            leaf_hash,
            proof_path,
            root_hash: self.root.clone(),
            tree_size: self.size,
        })
    }
    
    /// Verify a Merkle proof
    pub fn verify_proof(&self, proof: &MerkleProof) -> bool {
        if proof.root_hash != self.root {
            return false;
        }
        
        let mut current_hash = proof.leaf_hash.clone();
        
        for sibling in &proof.proof_path {
            current_hash = self.hash_pair(&current_hash, sibling);
        }
        
        current_hash == self.root
    }
}

/// Merkle proof structure (included in mint certificate)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleProof {
    pub leaf_hash: String,
    pub proof_path: Vec<String>,
    pub root_hash: String,
    pub tree_size: u64,
}

impl MerkleProof {
    /// Verify this proof against a given root
    pub fn verify(&self, expected_root: &str) -> bool {
        let mut current_hash = self.leaf_hash.clone();
        
        for sibling in &self.proof_path {
            let mut hasher = Sha256::new();
            hasher.update(current_hash.as_bytes());
            hasher.update(sibling.as_bytes());
            current_hash = hex::encode(hasher.finalize());
        }
        
        current_hash == expected_root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_merkle_tree_single_leaf() {
        let mut tree = MintMerkleTree::new();
        tree.add_mint("0xabc".to_string());
        
        assert_eq!(tree.size, 1);
        assert!(!tree.root.is_empty());
    }
    
    #[test]
    fn test_merkle_tree_multiple_leaves() {
        let mut tree = MintMerkleTree::new();
        tree.add_mint("0xaaa".to_string());
        tree.add_mint("0xbbb".to_string());
        tree.add_mint("0xccc".to_string());
        tree.add_mint("0xddd".to_string());
        
        assert_eq!(tree.size, 4);
        assert_eq!(tree.leaves.len(), 4);
        assert!(!tree.root.is_empty());
    }
    
    #[test]
    fn test_merkle_proof_generation_and_verification() {
        let mut tree = MintMerkleTree::new();
        tree.add_mint("0xmint1".to_string());
        tree.add_mint("0xmint2".to_string());
        tree.add_mint("0xmint3".to_string());
        
        let proof = tree.generate_proof(1).unwrap();
        assert!(tree.verify_proof(&proof));
        assert_eq!(proof.leaf_hash, "0xmint2");
        assert_eq!(proof.root_hash, tree.root);
    }
    
    #[test]
    fn test_merkle_proof_verification() {
        let mut tree = MintMerkleTree::new();
        tree.add_mint("0xa".to_string());
        tree.add_mint("0xb".to_string());
        
        let proof = tree.generate_proof(0).unwrap();
        assert!(proof.verify(&tree.root));
    }
}
