use payment_engine::{PaymentEngine, Transaction};
use std::env;
use std::error::Error;
use std::fs::File;
use std::io;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <transactions.csv>", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let file = File::open(input_file)?;
    let mut reader = csv::Reader::from_reader(file);

    let mut engine = PaymentEngine::new();

    for (line_num, result) in reader.deserialize::<Transaction>().enumerate() {
        let transaction = match result {
            Ok(tx) => tx,
            Err(e) => {
                eprintln!(
                    "Warning: Failed to parse transaction on line {}: {}",
                    line_num + 2,
                    e
                );
                continue;
            }
        };

        if let Err(e) = engine.process_transaction(transaction) {
            eprintln!(
                "Warning: Failed to process transaction on line {}: {}",
                line_num + 2,
                e
            );
        }
    }

    // Output results
    let mut wtr = csv::Writer::from_writer(io::stdout());
    wtr.write_record(&["client", "available", "held", "total", "locked"])?;

    for account in engine.get_accounts() {
        wtr.serialize(account)?;
    }

    wtr.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use payment_engine::TransactionType;
    use rust_decimal_macros::dec;

    #[test]
    fn test_deposit() {
        let mut engine = PaymentEngine::new();
        let transaction = Transaction {
            transaction_type: TransactionType::Deposit,
            client: 1,
            tx: 1,
            amount: Some(dec!(1.0)),
        };

        engine.process_transaction(transaction).unwrap();
        let accounts = engine.get_accounts();

        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].client, 1);
        assert_eq!(accounts[0].available, dec!(1.0));
        assert_eq!(accounts[0].held, dec!(0.0));
        assert_eq!(accounts[0].total, dec!(1.0));
        assert_eq!(accounts[0].locked, false);
    }

    #[test]
    fn test_withdrawal_insufficient_funds() {
        let mut engine = PaymentEngine::new();
        let transaction = Transaction {
            transaction_type: TransactionType::Withdrawal,
            client: 1,
            tx: 1,
            amount: Some(dec!(2.0)),
        };

        let result = engine.process_transaction(transaction);
        assert!(result.is_err());
    }

    #[test]
    fn test_dispute_flow() {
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

        let accounts = engine.get_accounts();
        assert_eq!(accounts[0].available, dec!(0.0));
        assert_eq!(accounts[0].held, dec!(10.0));
        assert_eq!(accounts[0].total, dec!(10.0));
    }
}
