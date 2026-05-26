#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::Address as _,
    Address,
    Env,
    String,
};

#[test]
fn test_create_goal() {

    let env = Env::default();

    let contract_id =
        env.register_contract(None, SaveShield);

    let client =
        SaveShieldClient::new(&env, &contract_id);

    let user = Address::generate(&env);

    client.create_goal(
        &user,
        &String::from_str(&env, "Laptop"),
        &5000,
    );

    let goal = client.get_goal(&user);

    assert_eq!(goal.target, 5000);
}

#[test]
fn test_deposit() {

    let env = Env::default();

    let contract_id =
        env.register_contract(None, SaveShield);

    let client =
        SaveShieldClient::new(&env, &contract_id);

    let user = Address::generate(&env);

    client.create_goal(
        &user,
        &String::from_str(&env, "Phone"),
        &10000,
    );

    client.deposit(&user, &3000);

    let goal = client.get_goal(&user);

    assert_eq!(goal.saved, 3000);
}

#[test]
fn test_purchase_warning() {

    let env = Env::default();

    let contract_id =
        env.register_contract(None, SaveShield);

    let client =
        SaveShieldClient::new(&env, &contract_id);

    let user = Address::generate(&env);

    client.create_goal(
        &user,
        &String::from_str(&env, "Bike"),
        &5000,
    );

    client.deposit(&user, &2000);

    let result = client.attempt_purchase(
        &user,
        &500,
        &true,
    );

    assert_eq!(
        result,
        String::from_str(
            &env,
            "Warning: This purchase may delay your savings goal."
        )
    );
}

#[test]
fn test_cancel_purchase() {

    let env = Env::default();

    let contract_id =
        env.register_contract(None, SaveShield);

    let client =
        SaveShieldClient::new(&env, &contract_id);

    let user = Address::generate(&env);

    client.create_goal(
        &user,
        &String::from_str(&env, "Travel"),
        &8000,
    );

    client.deposit(&user, &4000);

    client.attempt_purchase(
        &user,
        &1000,
        &false,
    );

    let goal = client.get_goal(&user);

    assert_eq!(goal.saved, 4000);
}

#[test]
fn test_purchase_record() {

    let env = Env::default();

    let contract_id =
        env.register_contract(None, SaveShield);

    let client =
        SaveShieldClient::new(&env, &contract_id);

    let user = Address::generate(&env);

    client.create_goal(
        &user,
        &String::from_str(&env, "Emergency"),
        &10000,
    );

    client.deposit(&user, &6000);

    client.attempt_purchase(
        &user,
        &500,
        &true,
    );

    let purchase =
        client.get_purchase(&user);

    assert_eq!(purchase.amount, 500);
}