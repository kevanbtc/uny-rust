use super::state::{Action, Experience, State};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

/// Q-Learning agent with experience replay
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QLearningAgent {
    /// Q-table: maps (state, action) -> Q-value
    q_table: HashMap<StateActionKey, f64>,
    
    /// Learning rate (α)
    learning_rate: f64,
    
    /// Discount factor (γ)
    discount_factor: f64,
    
    /// Exploration rate (ε)
    epsilon: f64,
    
    /// Experience replay buffer
    #[serde(skip)]
    replay_buffer: VecDeque<Experience>,
    
    /// Maximum replay buffer size
    replay_buffer_size: usize,
    
    /// Batch size for experience replay
    batch_size: usize,
    
    /// Total training steps
    training_steps: usize,
}

/// Key for Q-table (state, action) pair
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct StateActionKey {
    state: State,
    action_index: usize, // Index into Action::all_actions()
}

impl StateActionKey {
    fn new(state: State, action: &Action) -> Self {
        let action_index = Action::all_actions()
            .iter()
            .position(|a| std::mem::discriminant(a) == std::mem::discriminant(action))
            .unwrap_or(0);
        
        Self {
            state,
            action_index,
        }
    }
}

impl QLearningAgent {
    /// Create a new Q-Learning agent
    pub fn new(
        learning_rate: f64,
        discount_factor: f64,
        epsilon: f64,
        replay_buffer_size: usize,
        batch_size: usize,
    ) -> Self {
        Self {
            q_table: HashMap::new(),
            learning_rate,
            discount_factor,
            epsilon,
            replay_buffer: VecDeque::with_capacity(replay_buffer_size),
            replay_buffer_size,
            batch_size,
            training_steps: 0,
        }
    }

    /// Create agent with default hyperparameters
    pub fn default() -> Self {
        Self::new(
            0.01,   // learning_rate
            0.95,   // discount_factor
            0.1,    // epsilon
            10000,  // replay_buffer_size
            32,     // batch_size
        )
    }

    /// Get Q-value for a state-action pair
    pub fn get_q_value(&self, state: &State, action: &Action) -> f64 {
        let key = StateActionKey::new(*state, action);
        *self.q_table.get(&key).unwrap_or(&0.0)
    }

    /// Set Q-value for a state-action pair
    fn set_q_value(&mut self, state: &State, action: &Action, value: f64) {
        let key = StateActionKey::new(*state, action);
        self.q_table.insert(key, value);
    }

    /// Get the best action for a state (exploitation)
    pub fn best_action(&self, state: &State) -> Action {
        let actions = Action::all_actions();
        
        let mut best_action = actions[0].clone();
        let mut best_q = self.get_q_value(state, &best_action);

        for action in actions.iter().skip(1) {
            let q = self.get_q_value(state, action);
            if q > best_q {
                best_q = q;
                best_action = action.clone();
            }
        }

        best_action
    }

    /// Get max Q-value for a state
    fn max_q_value(&self, state: &State) -> f64 {
        let actions = Action::all_actions();
        
        actions
            .iter()
            .map(|action| self.get_q_value(state, action))
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// Choose an action using ε-greedy policy
    pub fn choose_action(&self, state: &State) -> Action {
        let mut rng = rand::thread_rng();
        
        if rng.gen::<f64>() < self.epsilon {
            // Explore: random action
            Action::random()
        } else {
            // Exploit: best known action
            self.best_action(state)
        }
    }

    /// Store an experience in the replay buffer
    pub fn store_experience(&mut self, experience: Experience) {
        if self.replay_buffer.len() >= self.replay_buffer_size {
            self.replay_buffer.pop_front();
        }
        self.replay_buffer.push_back(experience);
    }

    /// Update Q-value using the Bellman equation
    fn update_q_value(&mut self, state: &State, action: &Action, reward: f64, next_state: &State) {
        let current_q = self.get_q_value(state, action);
        let max_next_q = self.max_q_value(next_state);
        
        // Q(s, a) ← Q(s, a) + α[r + γ·max Q(s', a') - Q(s, a)]
        let new_q = current_q + self.learning_rate * 
                    (reward + self.discount_factor * max_next_q - current_q);
        
        self.set_q_value(state, action, new_q);
    }

    /// Train on a single experience
    pub fn train_single(&mut self, experience: &Experience) {
        self.update_q_value(
            &experience.state,
            &experience.action,
            experience.reward,
            &experience.next_state,
        );
        self.training_steps += 1;
    }

    /// Train on a batch of experiences from replay buffer
    pub fn train_batch(&mut self) -> usize {
        if self.replay_buffer.len() < self.batch_size {
            return 0;
        }

        let mut rng = rand::thread_rng();
        // Clone experiences to avoid borrow issues
        let buffer_vec: Vec<Experience> = self.replay_buffer.iter().cloned().collect();
        
        let mut trained = 0;
        for _ in 0..self.batch_size {
            let idx = rng.gen_range(0..buffer_vec.len());
            let experience = &buffer_vec[idx];
            
            self.update_q_value(
                &experience.state,
                &experience.action,
                experience.reward,
                &experience.next_state,
            );
            
            trained += 1;
        }

        self.training_steps += trained;
        trained
    }

    /// Decay epsilon (reduce exploration over time)
    pub fn decay_epsilon(&mut self, decay_rate: f64, min_epsilon: f64) {
        self.epsilon = (self.epsilon * decay_rate).max(min_epsilon);
    }

    /// Get agent statistics
    pub fn stats(&self) -> AgentStats {
        AgentStats {
            q_table_size: self.q_table.len(),
            training_steps: self.training_steps,
            replay_buffer_size: self.replay_buffer.len(),
            epsilon: self.epsilon,
            learning_rate: self.learning_rate,
            discount_factor: self.discount_factor,
        }
    }

    /// Get the Q-table for inspection
    pub fn get_q_table(&self) -> &HashMap<StateActionKey, f64> {
        &self.q_table
    }

    /// Export agent to file
    pub fn save(&self, path: &str) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Load agent from file
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let json = std::fs::read_to_string(path)?;
        let mut agent: Self = serde_json::from_str(&json)?;
        agent.replay_buffer = VecDeque::with_capacity(agent.replay_buffer_size);
        Ok(agent)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStats {
    pub q_table_size: usize,
    pub training_steps: usize,
    pub replay_buffer_size: usize,
    pub epsilon: f64,
    pub learning_rate: f64,
    pub discount_factor: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rl::state::*;

    #[test]
    fn test_agent_creation() {
        let agent = QLearningAgent::default();
        assert_eq!(agent.learning_rate, 0.01);
        assert_eq!(agent.epsilon, 0.1);
    }

    #[test]
    fn test_q_value_operations() {
        let mut agent = QLearningAgent::default();
        let state = State::from_metrics(5.0, 10.0, 9.0, 0.2, 100.0, 50.0, 20.0, 14);
        let action = Action::IncreaseFees(0.1);

        assert_eq!(agent.get_q_value(&state, &action), 0.0);

        agent.set_q_value(&state, &action, 5.0);
        assert_eq!(agent.get_q_value(&state, &action), 5.0);
    }

    #[test]
    fn test_experience_storage() {
        let mut agent = QLearningAgent::default();
        let state = State::from_metrics(5.0, 10.0, 9.0, 0.2, 100.0, 50.0, 20.0, 14);
        let next_state = State::from_metrics(6.0, 11.0, 10.0, 0.25, 110.0, 55.0, 22.0, 15);

        let exp = Experience {
            state,
            action: Action::IncreaseFees(0.1),
            reward: 10.0,
            next_state,
            done: false,
        };

        agent.store_experience(exp);
        assert_eq!(agent.replay_buffer.len(), 1);
    }

    #[test]
    fn test_bellman_update() {
        let mut agent = QLearningAgent::default();
        let state = State::from_metrics(5.0, 10.0, 9.0, 0.2, 100.0, 50.0, 20.0, 14);
        let next_state = State::from_metrics(6.0, 12.0, 10.0, 0.25, 110.0, 55.0, 22.0, 15);
        let action = Action::IncreaseFees(0.1);

        agent.update_q_value(&state, &action, 10.0, &next_state);
        
        let q = agent.get_q_value(&state, &action);
        assert!(q > 0.0); // Should have increased from 0
    }

    #[test]
    fn test_epsilon_decay() {
        let mut agent = QLearningAgent::default();
        let initial_epsilon = agent.epsilon;

        agent.decay_epsilon(0.99, 0.01);
        assert!(agent.epsilon < initial_epsilon);
        assert!(agent.epsilon >= 0.01);
    }
}
