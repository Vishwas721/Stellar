#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, Symbol, Vec, vec, symbol_short,
};

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum BetStatus {
    Open,       // Bet created, waiting for opponent
    Active,     // Both parties have joined, waiting for resolution
    Resolved,   // Bet resolved, winner determined
    Cancelled,  // Bet cancelled before acceptance
}

#[derive(Clone, Debug)]
#[contracttype]
pub struct Bet {
    pub id: u64,
    pub creator: Address,
    pub opponent: Option<Address>,
    pub amount: i128,
    pub token: Address,
    pub description: Symbol,
    pub oracle: Address,      // Who can resolve the bet
    pub status: BetStatus,
    pub winner: Option<Address>,
    pub created_at: u64,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Bet(u64),           // Bet ID -> Bet
    BetCounter,         // Total number of bets created
    Admin,              // Contract admin
}

#[contract]
pub struct BettingPlatform;

#[contractimpl]
impl BettingPlatform {
    /// Initialize the contract with an admin
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::BetCounter, &0u64);
    }

    /// Create a new bet
    /// Returns the bet ID
    pub fn create_bet(
        env: Env,
        creator: Address,
        amount: i128,
        token: Address,
        description: Symbol,
        oracle: Address,
    ) -> u64 {
        creator.require_auth();

        if amount <= 0 {
            panic!("Amount must be positive");
        }

        // Transfer tokens from creator to contract (escrow)
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&creator, &env.current_contract_address(), &amount);

        // Get next bet ID
        let bet_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::BetCounter)
            .unwrap_or(0);
        
        let new_bet = Bet {
            id: bet_id,
            creator: creator.clone(),
            opponent: None,
            amount,
            token: token.clone(),
            description,
            oracle,
            status: BetStatus::Open,
            winner: None,
            created_at: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&DataKey::Bet(bet_id), &new_bet);
        env.storage().instance().set(&DataKey::BetCounter, &(bet_id + 1));

        env.events()
            .publish((symbol_short!("bet_new"), bet_id), creator);

        bet_id
    }

    /// Accept an open bet
    pub fn accept_bet(env: Env, bet_id: u64, opponent: Address) {
        opponent.require_auth();

        let mut bet: Bet = env
            .storage()
            .persistent()
            .get(&DataKey::Bet(bet_id))
            .expect("Bet not found");

        if bet.status != BetStatus::Open {
            panic!("Bet is not open");
        }

        if bet.creator == opponent {
            panic!("Cannot bet against yourself");
        }

        // Transfer matching amount from opponent to contract
        let token_client = token::Client::new(&env, &bet.token);
        token_client.transfer(&opponent, &env.current_contract_address(), &bet.amount);

        bet.opponent = Some(opponent.clone());
        bet.status = BetStatus::Active;

        env.storage().persistent().set(&DataKey::Bet(bet_id), &bet);

        env.events()
            .publish((symbol_short!("bet_join"), bet_id), opponent);
    }

    /// Resolve a bet and distribute winnings
    pub fn resolve_bet(env: Env, bet_id: u64, winner: Address) {
        let mut bet: Bet = env
            .storage()
            .persistent()
            .get(&DataKey::Bet(bet_id))
            .expect("Bet not found");

        // Only oracle can resolve
        bet.oracle.require_auth();

        if bet.status != BetStatus::Active {
            panic!("Bet is not active");
        }

        // Verify winner is one of the participants
        let opponent = bet.opponent.as_ref().expect("No opponent");
        if winner != bet.creator && winner != *opponent {
            panic!("Winner must be a participant");
        }

        bet.winner = Some(winner.clone());
        bet.status = BetStatus::Resolved;

        // Calculate total pot and payout
        let total_pot = bet.amount * 2;
        let platform_fee = total_pot / 50; // 2% fee
        let winner_payout = total_pot - platform_fee;

        // Transfer winnings to winner
        let token_client = token::Client::new(&env, &bet.token);
        token_client.transfer(&env.current_contract_address(), &winner, &winner_payout);

        // Transfer fee to admin
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        token_client.transfer(&env.current_contract_address(), &admin, &platform_fee);

        env.storage().persistent().set(&DataKey::Bet(bet_id), &bet);

        env.events()
            .publish((symbol_short!("bet_win"), bet_id), winner);
    }

    /// Cancel an open bet and refund creator
    pub fn cancel_bet(env: Env, bet_id: u64) {
        let mut bet: Bet = env
            .storage()
            .persistent()
            .get(&DataKey::Bet(bet_id))
            .expect("Bet not found");

        bet.creator.require_auth();

        if bet.status != BetStatus::Open {
            panic!("Only open bets can be cancelled");
        }

        bet.status = BetStatus::Cancelled;

        // Refund creator
        let token_client = token::Client::new(&env, &bet.token);
        token_client.transfer(&env.current_contract_address(), &bet.creator, &bet.amount);

        env.storage().persistent().set(&DataKey::Bet(bet_id), &bet);

        env.events()
            .publish((symbol_short!("bet_void"), bet_id), bet.creator);
    }

    /// Get bet details
    pub fn get_bet(env: Env, bet_id: u64) -> Bet {
        env.storage()
            .persistent()
            .get(&DataKey::Bet(bet_id))
            .expect("Bet not found")
    }

    /// Get total number of bets
    pub fn get_bet_count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::BetCounter).unwrap_or(0)
    }

    /// List active bets (simplified - returns IDs)
    pub fn list_open_bets(env: Env) -> Vec<u64> {
        let count: u64 = env.storage().instance().get(&DataKey::BetCounter).unwrap_or(0);
        let mut open_bets = vec![&env];

        for i in 0..count {
            if let Some(bet) = env.storage().persistent().get::<DataKey, Bet>(&DataKey::Bet(i)) {
                if bet.status == BetStatus::Open {
                    open_bets.push_back(i);
                }
            }
        }

        open_bets
    }
}

mod test;
