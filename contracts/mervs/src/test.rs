#![cfg(test)]

use super::*;
use soroban_sdk::{Env, Address};

#[test]
fn test_happy_path_delivery() {
    let env = Env::default();
    env.mock_all_auths(); // ✅ REQUIRED

    let contract = MelinPayContract;

    let customer = Address::generate(&env);
    let rider = Address::generate(&env);

    contract.create_delivery(env.clone(), customer.clone(), rider.clone(), 100);

    contract.confirm_delivery(env.clone(), rider.clone());

    let result = contract.release_payment(env.clone());
    assert_eq!(result, 100);
}

#[test]
#[should_panic]
fn test_unauthorized_rider() {
    let env = Env::default();
    env.mock_all_auths(); // ✅ REQUIRED

    let contract = MelinPayContract;

    let customer = Address::generate(&env);
    let rider = Address::generate(&env);
    let fake_rider = Address::generate(&env);

    contract.create_delivery(env.clone(), customer.clone(), rider.clone(), 100);

    contract.confirm_delivery(env.clone(), fake_rider.clone());
}

#[test]
fn test_state_update_after_confirmation() {
    let env = Env::default();
    env.mock_all_auths(); // ✅ REQUIRED

    let contract = MelinPayContract;

    let customer = Address::generate(&env);
    let rider = Address::generate(&env);

    contract.create_delivery(env.clone(), customer.clone(), rider.clone(), 100);
    contract.confirm_delivery(env.clone(), rider.clone());

    let delivery = contract.get_delivery(env.clone());
    assert_eq!(delivery.delivered, true);
}

#[test]
fn test_initial_delivery_state() {
    let env = Env::default();
    env.mock_all_auths(); // ✅ REQUIRED

    let contract = MelinPayContract;

    let customer = Address::generate(&env);
    let rider = Address::generate(&env);

    contract.create_delivery(env.clone(), customer.clone(), rider.clone(), 100);

    let delivery = contract.get_delivery(env.clone());
    assert_eq!(delivery.amount, 100);
}

#[test]
#[should_panic]
fn test_release_without_confirmation() {
    let env = Env::default();
    env.mock_all_auths(); // ✅ REQUIRED

    let contract = MelinPayContract;

    let customer = Address::generate(&env);
    let rider = Address::generate(&env);

    contract.create_delivery(env.clone(), customer.clone(), rider.clone(), 100);

    contract.release_payment(env.clone());
}
