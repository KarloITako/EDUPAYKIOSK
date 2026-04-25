#![cfg(test)]

use super::*;
use soroban_sdk::{Env, Symbol, Address};

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_happy_path() {
        let env = Env::default();
        let contract_id = env.register_contract(None, EduPayKiosk);
        let client = EduPayKioskClient::new(&env, &contract_id);

        let payer = Address::random(&env);
        let school = Address::random(&env);
        let student_id = Symbol::short("STU1");

        client.pay_tuition(&student_id, &payer, &school, &1000);

        let result = client.get_payment(&student_id);
        assert_eq!(result.amount, 1000);
    }

    #[test]
    fn test_unauthorized() {
        let env = Env::default();
        let contract_id = env.register_contract(None, EduPayKiosk);
        let client = EduPayKioskClient::new(&env, &contract_id);

        let payer = Address::random(&env);
        let school = Address::random(&env);
        let student_id = Symbol::short("STU2");

        let result = std::panic::catch_unwind(|| {
            client.pay_tuition(&student_id, &payer, &school, &1000);
        });

        assert!(result.is_err());
    }

    #[test]
    fn test_state_verification() {
        let env = Env::default();
        let contract_id = env.register_contract(None, EduPayKiosk);
        let client = EduPayKioskClient::new(&env, &contract_id);

        let payer = Address::random(&env);
        let school = Address::random(&env);
        let student_id = Symbol::short("STU3");

        client.pay_tuition(&student_id, &payer, &school, &2000);

        let stored = client.get_payment(&student_id);
        assert_eq!(stored.student_id, student_id);
    }

    #[test]
    fn test_multiple_payment_override() {
        let env = Env::default();
        let contract_id = env.register_contract(None, EduPayKiosk);
        let client = EduPayKioskClient::new(&env, &contract_id);

        let payer = Address::random(&env);
        let school = Address::random(&env);
        let student_id = Symbol::short("STU4");

        client.pay_tuition(&student_id, &payer, &school, &3000);

        let stored = client.get_payment(&student_id);
        assert_eq!(stored.amount, 3000);
    }

    #[test]
    fn test_zero_amount() {
        let env = Env::default();
        let contract_id = env.register_contract(None, EduPayKiosk);
        let client = EduPayKioskClient::new(&env, &contract_id);

        let payer = Address::random(&env);
        let school = Address::random(&env);
        let student_id = Symbol::short("STU5");

        client.pay_tuition(&student_id, &payer, &school, &0);

        let stored = client.get_payment(&student_id);
        assert_eq!(stored.amount, 0);
    }
}
