#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, BytesN, Env, String,
};

#[contracttype]
pub enum DataKey {
    Admin,
    TokenAddr, // The address of the PHP or XLM token contract
    Citizen(Address),
    NfcToAddr(String),
}

#[contract]
pub struct AyudaContract;

#[contractimpl]
impl AyudaContract {
    pub fn init(env: Env, admin: Address, token_addr: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already init");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::TokenAddr, &token_addr);
    }

    pub fn claim_aid(env: Env, citizen_addr: Address, nfc_hash: String) {
        citizen_addr.require_auth();

        // 1. Identity Check
        let bound_addr: Address = env
            .storage()
            .persistent()
            .get(&DataKey::NfcToAddr(nfc_hash))
            .expect("Invalid Card");
        assert!(bound_addr == citizen_addr, "Card mismatch");

        // 2. Balance Check
        let mut data: CitizenData = env
            .storage()
            .persistent()
            .get(&DataKey::Citizen(citizen_addr.clone()))
            .expect("No record");
        let amount = data.aid_balance;
        assert!(amount > 0, "No aid available");

        // 3. THE ACTUAL MONEY MOVE
        let token_addr: Address = env.storage().instance().get(&DataKey::TokenAddr).unwrap();
        let client = token::Client::new(&env, &token_addr);

        // Transfer from Contract Vault to Citizen
        client.transfer(&env.current_contract_address(), &citizen_addr, &amount);

        // 4. Reset & Emit
        data.aid_balance = 0;
        env.storage()
            .persistent()
            .set(&DataKey::Citizen(citizen_addr.clone()), &data);
        env.events()
            .publish((symbol_short!("paid"), citizen_addr), amount);
    }
}

