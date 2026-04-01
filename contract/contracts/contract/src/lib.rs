#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, String, Symbol, symbol_short};

const ORACLE: Symbol = symbol_short!("ORACLE");

#[contract]
pub struct PredictionContract;

#[contractimpl]
impl PredictionContract {
    pub fn init(env: Env, oracle: Address) {
        if env.storage().instance().has(&ORACLE) { panic!("Already initialized"); }
        env.storage().instance().set(&ORACLE, &oracle);
    }

    pub fn set_result(env: Env, oracle: Address, game_id: String, result_data: String) {
        oracle.require_auth();
        let stored_oracle: Address = env.storage().instance().get(&ORACLE).unwrap();
        if oracle != stored_oracle { panic!("Not authorized"); }
        env.storage().persistent().set(&game_id, &result_data);
    }

    pub fn get_result(env: Env, game_id: String) -> String {
        env.storage().persistent().get(&game_id).unwrap_or(String::from_str(&env, "Result pending"))
    }
}
