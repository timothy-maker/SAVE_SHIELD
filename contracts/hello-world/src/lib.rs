#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    Address,
    Env,
    String,
};

#[contracttype]
#[derive(Clone)]
pub struct Goal {
    pub target: i128,
    pub saved: i128,
    pub name: String,
}

#[contracttype]
#[derive(Clone)]
pub struct Purchase {
    pub amount: i128,
    pub approved: bool,
    pub warning: String,
}

#[contracttype]
pub enum DataKey {
    Goal(Address),
    Purchase(Address),
}

#[contract]
pub struct SaveShield;

#[contractimpl]
impl SaveShield {

    // Create a savings goal
    pub fn create_goal(
        env: Env,
        user: Address,
        name: String,
        target: i128,
    ) {

        user.require_auth();

        let goal = Goal {
            target,
            saved: 0,
            name,
        };

        env.storage()
            .instance()
            .set(&DataKey::Goal(user), &goal);
    }

    // Add money to savings
    pub fn deposit(
        env: Env,
        user: Address,
        amount: i128,
    ) {

        user.require_auth();

        let mut goal: Goal = env.storage()
            .instance()
            .get(&DataKey::Goal(user.clone()))
            .unwrap();

        goal.saved += amount;

        env.storage()
            .instance()
            .set(&DataKey::Goal(user), &goal);
    }

    // Attempt purchase with warning
    pub fn attempt_purchase(
        env: Env,
        user: Address,
        amount: i128,
        approve: bool,
    ) -> String {

        user.require_auth();

        let mut goal: Goal = env.storage()
            .instance()
            .get(&DataKey::Goal(user.clone()))
            .unwrap();

        let remaining = goal.saved - amount;

        let warning = if remaining < goal.target {
            String::from_str(
                &env,
                "Warning: This purchase may delay your savings goal."
            )
        } else {
            String::from_str(
                &env,
                "Purchase safe."
            )
        };

        if approve {
            goal.saved -= amount;

            env.storage()
                .instance()
                .set(&DataKey::Goal(user.clone()), &goal);
        }

        let purchase = Purchase {
            amount,
            approved: approve,
            warning: warning.clone(),
        };

        env.storage()
            .instance()
            .set(&DataKey::Purchase(user), &purchase);

        warning
    }

    // View current goal
    pub fn get_goal(
        env: Env,
        user: Address,
    ) -> Goal {

        env.storage()
            .instance()
            .get(&DataKey::Goal(user))
            .unwrap()
    }

    // View latest purchase
    pub fn get_purchase(
        env: Env,
        user: Address,
    ) -> Purchase {

        env.storage()
            .instance()
            .get(&DataKey::Purchase(user))
            .unwrap()
    }
}