#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, Symbol};

#[contracttype]
#[derive(Clone)]
pub struct Delivery {
    pub customer: Address,
    pub rider: Address,
    pub amount: i128,
    pub delivered: bool,
}

const DELIVERY_KEY: Symbol = Symbol::short("delivery");

#[contract]
pub struct MelinPayContract;

#[contractimpl]
impl MelinPayContract {

    pub fn create_delivery(
        env: Env,
        customer: Address,
        rider: Address,
        amount: i128,
    ) {
        customer.require_auth();

        let delivery = Delivery {
            customer,
            rider,
            amount,
            delivered: false,
        };

        env.storage().instance().set(&DELIVERY_KEY, &delivery);
    }

    pub fn confirm_delivery(env: Env, caller: Address) {
        caller.require_auth();

        let mut delivery: Delivery = env
            .storage()
            .instance()
            .get(&DELIVERY_KEY)
            .expect("No delivery found");

        if caller != delivery.rider {
            panic!("Only rider can confirm delivery");
        }

        delivery.delivered = true;

        env.storage().instance().set(&DELIVERY_KEY, &delivery);
    }

    pub fn release_payment(env: Env) -> i128 {
        let delivery: Delivery = env
            .storage()
            .instance()
            .get(&DELIVERY_KEY)
            .expect("No delivery found");

        if !delivery.delivered {
            panic!("Delivery not confirmed yet");
        }

        delivery.amount
    }

    pub fn get_delivery(env: Env) -> Delivery {
        env.storage()
            .instance()
            .get(&DELIVERY_KEY)
            .expect("No delivery found")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{Env, Address};

    #[test]
    fn test_happy_path_delivery() {
        let env = Env::default();
        env.mock_all_auths();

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
        env.mock_all_auths();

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
        env.mock_all_auths();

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
        env.mock_all_auths();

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
        env.mock_all_auths();

        let contract = MelinPayContract;

        let customer = Address::generate(&env);
        let rider = Address::generate(&env);

        contract.create_delivery(env.clone(), customer.clone(), rider.clone(), 100);

        contract.release_payment(env.clone());
    }
}


