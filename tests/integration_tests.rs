use payment_engine::{PaymentEngine, Transaction, TransactionType};
use rust_decimal_macros::dec;

#[test]
fn test_complete_flow() {
    let mut engine = PaymentEngine::new();

    // Deposit
    let deposit = Transaction {
        transaction_type: TransactionType::Deposit,
        client: 1,
        tx: 1,
        amount: Some(dec!(10.0)),
    };
    engine.process_transaction(deposit).unwrap();

    // Dispute the deposit
    let dispute = Transaction {
        transaction_type: TransactionType::Dispute,
        client: 1,
        tx: 1,
        amount: None,
    };
    engine.process_transaction(dispute).unwrap();

    // Withdrawal (should fail due to insufficient available funds)
    let withdrawal = Transaction {
        transaction_type: TransactionType::Withdrawal,
        client: 1,
        tx: 2,
        amount: Some(dec!(3.0)),
    };
    let result = engine.process_transaction(withdrawal);
    assert!(result.is_err()); // Should fail due to insufficient funds

    let accounts = engine.get_accounts();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].available, dec!(0.0)); // All funds are held
    assert_eq!(accounts[0].held, dec!(10.0)); // disputed amount
    assert_eq!(accounts[0].total, dec!(10.0));
    assert_eq!(accounts[0].locked, false);
}

#[test]
fn test_chargeback_flow() {
    let mut engine = PaymentEngine::new();

    // Deposit
    let deposit = Transaction {
        transaction_type: TransactionType::Deposit,
        client: 1,
        tx: 1,
        amount: Some(dec!(10.0)),
    };
    engine.process_transaction(deposit).unwrap();

    // Dispute
    let dispute = Transaction {
        transaction_type: TransactionType::Dispute,
        client: 1,
        tx: 1,
        amount: None,
    };
    engine.process_transaction(dispute).unwrap();

    // Chargeback
    let chargeback = Transaction {
        transaction_type: TransactionType::Chargeback,
        client: 1,
        tx: 1,
        amount: None,
    };
    engine.process_transaction(chargeback).unwrap();

    let accounts = engine.get_accounts();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].available, dec!(0.0));
    assert_eq!(accounts[0].held, dec!(0.0));
    assert_eq!(accounts[0].total, dec!(0.0));
    assert_eq!(accounts[0].locked, true);
}

#[test]
fn test_resolve_flow() {
    let mut engine = PaymentEngine::new();

    // Deposit
    let deposit = Transaction {
        transaction_type: TransactionType::Deposit,
        client: 1,
        tx: 1,
        amount: Some(dec!(10.0)),
    };
    engine.process_transaction(deposit).unwrap();

    // Dispute
    let dispute = Transaction {
        transaction_type: TransactionType::Dispute,
        client: 1,
        tx: 1,
        amount: None,
    };
    engine.process_transaction(dispute).unwrap();

    // Resolve
    let resolve = Transaction {
        transaction_type: TransactionType::Resolve,
        client: 1,
        tx: 1,
        amount: None,
    };
    engine.process_transaction(resolve).unwrap();

    let accounts = engine.get_accounts();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].available, dec!(10.0));
    assert_eq!(accounts[0].held, dec!(0.0));
    assert_eq!(accounts[0].total, dec!(10.0));
    assert_eq!(accounts[0].locked, false);
}

#[test]
fn test_multiple_clients() {
    let mut engine = PaymentEngine::new();

    // Client 1 deposit
    let deposit1 = Transaction {
        transaction_type: TransactionType::Deposit,
        client: 1,
        tx: 1,
        amount: Some(dec!(10.0)),
    };
    engine.process_transaction(deposit1).unwrap();

    // Client 2 deposit
    let deposit2 = Transaction {
        transaction_type: TransactionType::Deposit,
        client: 2,
        tx: 2,
        amount: Some(dec!(5.0)),
    };
    engine.process_transaction(deposit2).unwrap();

    let accounts = engine.get_accounts();
    assert_eq!(accounts.len(), 2);

    let client1 = accounts.iter().find(|a| a.client == 1).unwrap();
    let client2 = accounts.iter().find(|a| a.client == 2).unwrap();

    assert_eq!(client1.available, dec!(10.0));
    assert_eq!(client2.available, dec!(5.0));
}
