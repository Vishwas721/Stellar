#![cfg(test)]

use super::*;
use soroban_sdk::{symbol_short, testutils::Address as _, token, Address, Env};

fn create_token_contract<'a>(env: &Env, admin: &Address) -> (token::Client<'a>, token::StellarAssetClient<'a>) {
    let contract_address = env.register_stellar_asset_contract_v2(admin.clone());
    (
        token::Client::new(env, &contract_address.address()),
        token::StellarAssetClient::new(env, &contract_address.address()),
    )
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    client.initialize(&admin);
    
    let count = client.get_bet_count();
    assert_eq!(count, 0);
}

#[test]
fn test_create_bet() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let oracle = Address::generate(&env);

    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    let (token_client, token_admin_client) = create_token_contract(&env, &admin);
    token_admin_client.mint(&creator, &10000);

    client.initialize(&admin);

    let bet_id = client.create_bet(
        &creator,
        &1000,
        &token_client.address,
        &symbol_short!("team_a"),
        &oracle,
    );

    assert_eq!(bet_id, 0);
    assert_eq!(client.get_bet_count(), 1);

    let bet = client.get_bet(&bet_id);
    assert_eq!(bet.creator, creator);
    assert_eq!(bet.amount, 1000);
    assert_eq!(bet.status, BetStatus::Open);
    assert_eq!(bet.opponent, None);

    // Verify escrow
    assert_eq!(token_client.balance(&contract_id), 1000);
    assert_eq!(token_client.balance(&creator), 9000);
}

#[test]
fn test_accept_bet() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let opponent = Address::generate(&env);
    let oracle = Address::generate(&env);

    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    let (token_client, token_admin_client) = create_token_contract(&env, &admin);
    token_admin_client.mint(&creator, &10000);
    token_admin_client.mint(&opponent, &10000);

    client.initialize(&admin);

    let bet_id = client.create_bet(
        &creator,
        &1000,
        &token_client.address,
        &symbol_short!("team_a"),
        &oracle,
    );

    client.accept_bet(&bet_id, &opponent);

    let bet = client.get_bet(&bet_id);
    assert_eq!(bet.status, BetStatus::Active);
    assert_eq!(bet.opponent, Some(opponent.clone()));

    // Verify both amounts in escrow
    assert_eq!(token_client.balance(&contract_id), 2000);
    assert_eq!(token_client.balance(&creator), 9000);
    assert_eq!(token_client.balance(&opponent), 9000);
}

#[test]
fn test_resolve_bet_creator_wins() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let opponent = Address::generate(&env);
    let oracle = Address::generate(&env);

    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    let (token_client, token_admin_client) = create_token_contract(&env, &admin);
    token_admin_client.mint(&creator, &10000);
    token_admin_client.mint(&opponent, &10000);

    client.initialize(&admin);

    let bet_id = client.create_bet(
        &creator,
        &1000,
        &token_client.address,
        &symbol_short!("team_a"),
        &oracle,
    );

    client.accept_bet(&bet_id, &opponent);
    client.resolve_bet(&bet_id, &creator);

    let bet = client.get_bet(&bet_id);
    assert_eq!(bet.status, BetStatus::Resolved);
    assert_eq!(bet.winner, Some(creator.clone()));

    // Creator gets 98% of pot (2% fee)
    let expected_payout = 1960; // 2000 - 40 (2% fee)
    assert_eq!(token_client.balance(&creator), 9000 + expected_payout);
    assert_eq!(token_client.balance(&opponent), 9000);
    assert_eq!(token_client.balance(&admin), 40); // 2% platform fee
    assert_eq!(token_client.balance(&contract_id), 0);
}

#[test]
fn test_resolve_bet_opponent_wins() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let opponent = Address::generate(&env);
    let oracle = Address::generate(&env);

    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    let (token_client, token_admin_client) = create_token_contract(&env, &admin);
    token_admin_client.mint(&creator, &10000);
    token_admin_client.mint(&opponent, &10000);

    client.initialize(&admin);

    let bet_id = client.create_bet(
        &creator,
        &1000,
        &token_client.address,
        &symbol_short!("team_a"),
        &oracle,
    );

    client.accept_bet(&bet_id, &opponent);
    client.resolve_bet(&bet_id, &opponent);

    let bet = client.get_bet(&bet_id);
    assert_eq!(bet.status, BetStatus::Resolved);
    assert_eq!(bet.winner, Some(opponent.clone()));

    let expected_payout = 1960;
    assert_eq!(token_client.balance(&creator), 9000);
    assert_eq!(token_client.balance(&opponent), 9000 + expected_payout);
    assert_eq!(token_client.balance(&admin), 40);
}

#[test]
fn test_cancel_bet() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let oracle = Address::generate(&env);

    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    let (token_client, token_admin_client) = create_token_contract(&env, &admin);
    token_admin_client.mint(&creator, &10000);

    client.initialize(&admin);

    let bet_id = client.create_bet(
        &creator,
        &1000,
        &token_client.address,
        &symbol_short!("team_a"),
        &oracle,
    );

    client.cancel_bet(&bet_id);

    let bet = client.get_bet(&bet_id);
    assert_eq!(bet.status, BetStatus::Cancelled);

    // Creator gets refund
    assert_eq!(token_client.balance(&creator), 10000);
    assert_eq!(token_client.balance(&contract_id), 0);
}

#[test]
fn test_list_open_bets() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let opponent = Address::generate(&env);
    let oracle = Address::generate(&env);

    let contract_id = env.register(BettingPlatform, ());
    let client = BettingPlatformClient::new(&env, &contract_id);

    let (token_client, token_admin_client) = create_token_contract(&env, &admin);
    token_admin_client.mint(&creator, &100000);
    token_admin_client.mint(&opponent, &100000);

    client.initialize(&admin);

    // Create multiple bets
    client.create_bet(&creator, &1000, &token_client.address, &symbol_short!("bet1"), &oracle);
    let bet_id_2 = client.create_bet(&creator, &2000, &token_client.address, &symbol_short!("bet2"), &oracle);
    client.create_bet(&creator, &3000, &token_client.address, &symbol_short!("bet3"), &oracle);

    // Accept one bet
    client.accept_bet(&bet_id_2, &opponent);

    let open_bets = client.list_open_bets();
    assert_eq!(open_bets.len(), 2); // bet 0 and bet 2 are still open
}
