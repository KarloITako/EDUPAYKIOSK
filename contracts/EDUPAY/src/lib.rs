#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Address};

// Main contract
#[contract]
pub struct EduPayKiosk;

// Payment structure
#[contracttype]
#[derive(Clone)]
pub struct Payment {
    pub student_id: Symbol,
    pub payer: Address,
    pub school: Address,
    pub amount: i128,
}

// Storage key
#[contracttype]
pub enum DataKey {
    Payment(Symbol),
}

#[contractimpl]
impl EduPayKiosk {

    // Core MVP function: process tuition payment
    pub fn pay_tuition(
        env: Env,
        student_id: Symbol,
        payer: Address,
        school: Address,
        amount: i128,
    ) {
        // Ensure payer approves transaction
        payer.require_auth();

        // Store payment data on-chain
        let payment = Payment {
            student_id: student_id.clone(),
            payer: payer.clone(),
            school: school.clone(),
            amount,
        };

        env.storage().instance().set(&DataKey::Payment(student_id), &payment);
    }

    // Retrieve payment record
    pub fn get_payment(env: Env, student_id: Symbol) -> Payment {
        env.storage()
            .instance()
            .get(&DataKey::Payment(student_id))
            .unwrap()
    }
}

mod test;
