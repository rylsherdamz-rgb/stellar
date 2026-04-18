#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,             // Government Admin Address
    Citizen(Address),  // Stores CitizenData for an address
    NfcToAddr(String), // Maps Hashed NFC ID -> Wallet Address
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct CitizenData {
    pub citizen_id: String,
    pub aid_balance: i128,
    pub is_registered: bool,
}

#[contract]
pub struct AyudaContract;

#[contractimpl]
impl AyudaContract {
    /// Initialize the contract with the Government Admin address
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Admin-only: Register a citizen by binding their Wallet and NFC Hash
    pub fn register_citizen(
        env: Env,
        admin: Address,
        citizen_addr: Address,
        citizen_id: String,
        nfc_hash: String,
    ) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        assert!(
            admin == stored_admin,
            "Unauthorized: Only Admin can register"
        );

        let data = CitizenData {
            citizen_id,
            aid_balance: 0,
            is_registered: true,
        };

        // Bind Address to Data and NFC Hash to Address
        env.storage()
            .persistent()
            .set(&DataKey::Citizen(citizen_addr.clone()), &data);
        env.storage()
            .persistent()
            .set(&DataKey::NfcToAddr(nfc_hash), &citizen_addr);
    }

    /// Admin-only: Load aid (funds) into a citizen's virtual balance
    pub fn fund_aid(env: Env, admin: Address, citizen_addr: Address, amount: i128) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        assert!(admin == stored_admin, "Unauthorized");

        let mut data: CitizenData = env
            .storage()
            .persistent()
            .get(&DataKey::Citizen(citizen_addr.clone()))
            .expect("Citizen not registered");

        data.aid_balance += amount;
        env.storage()
            .persistent()
            .set(&DataKey::Citizen(citizen_addr), &data);
    }

    /// Citizen-only: Claim aid using the physical NFC tap (verified by hash)
    pub fn claim_aid(env: Env, citizen_addr: Address, nfc_hash: String) -> i128 {
        // Step 1: Prove the person tapping the phone owns the wallet (Biometrics via Freighter)
        citizen_addr.require_auth();

        // Step 2: Verify the NFC hash belongs to this specific wallet
        let bound_addr: Address = env
            .storage()
            .persistent()
            .get(&DataKey::NfcToAddr(nfc_hash))
            .expect("Invalid NFC Card: No binding found");

        assert!(
            bound_addr == citizen_addr,
            "Card Mismatch: This NFC does not belong to you"
        );

        // Step 3: Check balance and "payout"
        let mut data: CitizenData = env
            .storage()
            .persistent()
            .get(&DataKey::Citizen(citizen_addr.clone()))
            .expect("No citizen record found");

        let claim_amount = data.aid_balance;
        assert!(claim_amount > 0, "No aid available to claim");

        // Reset virtual balance
        data.aid_balance = 0;
        env.storage()
            .persistent()
            .set(&DataKey::Citizen(citizen_addr.clone()), &data);

        // Step 4: Emit Event (For Next.js to show success toast)
        env.events()
            .publish((symbol_short!("aid_paid"), citizen_addr), claim_amount);

        claim_amount
    }

    /// Read-only: Check remaining balance
    pub fn get_balance(env: Env, citizen_addr: Address) -> i128 {
        let data: CitizenData = env
            .storage()
            .persistent()
            .get(&DataKey::Citizen(citizen_addr))
            .unwrap_or(CitizenData {
                citizen_id: String::from_str(&env, "N/A"),
                aid_balance: 0,
                is_registered: false,
            });
        data.aid_balance
    }
}
