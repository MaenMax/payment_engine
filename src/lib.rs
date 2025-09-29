use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(rename = "type")]
    pub transaction_type: TransactionType,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientAccount {
    pub client: u16,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool,
}

#[derive(Debug, Clone)]
pub struct ProcessedTransaction {
    pub transaction: Transaction,
    pub disputed: bool,
}

pub struct PaymentEngine {
    accounts: HashMap<u16, ClientAccount>,
    transactions: HashMap<u32, ProcessedTransaction>,
}

impl PaymentEngine {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
            transactions: HashMap::new(),
        }
    }

    pub fn process_transaction(&mut self, transaction: Transaction) -> Result<(), Box<dyn Error>> {
        match transaction.transaction_type {
            TransactionType::Deposit => self.process_deposit(transaction),
            TransactionType::Withdrawal => self.process_withdrawal(transaction),
            TransactionType::Dispute => self.process_dispute(transaction),
            TransactionType::Resolve => self.process_resolve(transaction),
            TransactionType::Chargeback => self.process_chargeback(transaction),
        }
    }

    fn process_deposit(&mut self, transaction: Transaction) -> Result<(), Box<dyn Error>> {
        let amount = transaction.amount.ok_or("Deposit requires amount")?;

        if amount <= Decimal::ZERO {
            return Err("Deposit amount must be positive".into());
        }

        let account = self
            .accounts
            .entry(transaction.client)
            .or_insert(ClientAccount {
                client: transaction.client,
                available: Decimal::ZERO,
                held: Decimal::ZERO,
                total: Decimal::ZERO,
                locked: false,
            });

        account.available += amount;
        account.total += amount;

        self.transactions.insert(
            transaction.tx,
            ProcessedTransaction {
                transaction: transaction.clone(),
                disputed: false,
            },
        );

        Ok(())
    }

    fn process_withdrawal(&mut self, transaction: Transaction) -> Result<(), Box<dyn Error>> {
        let amount = transaction.amount.ok_or("Withdrawal requires amount")?;

        if amount <= Decimal::ZERO {
            return Err("Withdrawal amount must be positive".into());
        }

        let account = self
            .accounts
            .entry(transaction.client)
            .or_insert(ClientAccount {
                client: transaction.client,
                available: Decimal::ZERO,
                held: Decimal::ZERO,
                total: Decimal::ZERO,
                locked: false,
            });

        if account.locked {
            return Err("Cannot withdraw from locked account".into());
        }

        if account.available < amount {
            return Err("Insufficient funds for withdrawal".into());
        }

        account.available -= amount;
        account.total -= amount;

        self.transactions.insert(
            transaction.tx,
            ProcessedTransaction {
                transaction: transaction.clone(),
                disputed: false,
            },
        );

        Ok(())
    }

    fn process_dispute(&mut self, transaction: Transaction) -> Result<(), Box<dyn Error>> {
        let tx_id = transaction.tx;

        if let Some(processed_tx) = self.transactions.get_mut(&tx_id) {
            if processed_tx.disputed {
                return Err("Transaction already disputed".into());
            }

            let disputed_amount = processed_tx
                .transaction
                .amount
                .ok_or("Disputed transaction must have amount")?;

            if let Some(account) = self.accounts.get_mut(&transaction.client) {
                if account.locked {
                    return Err("Cannot dispute on locked account".into());
                }

                account.available -= disputed_amount;
                account.held += disputed_amount;
                processed_tx.disputed = true;
            }
        }

        Ok(())
    }

    fn process_resolve(&mut self, transaction: Transaction) -> Result<(), Box<dyn Error>> {
        let tx_id = transaction.tx;

        if let Some(processed_tx) = self.transactions.get_mut(&tx_id) {
            if !processed_tx.disputed {
                return Err("Transaction is not under dispute".into());
            }

            let resolved_amount = processed_tx
                .transaction
                .amount
                .ok_or("Resolved transaction must have amount")?;

            if let Some(account) = self.accounts.get_mut(&transaction.client) {
                if account.locked {
                    return Err("Cannot resolve on locked account".into());
                }

                account.available += resolved_amount;
                account.held -= resolved_amount;
                processed_tx.disputed = false;
            }
        }

        Ok(())
    }

    fn process_chargeback(&mut self, transaction: Transaction) -> Result<(), Box<dyn Error>> {
        let tx_id = transaction.tx;

        if let Some(processed_tx) = self.transactions.get_mut(&tx_id) {
            if !processed_tx.disputed {
                return Err("Transaction is not under dispute".into());
            }

            let chargeback_amount = processed_tx
                .transaction
                .amount
                .ok_or("Chargeback transaction must have amount")?;

            if let Some(account) = self.accounts.get_mut(&transaction.client) {
                account.held -= chargeback_amount;
                account.total -= chargeback_amount;
                account.locked = true;
                processed_tx.disputed = false;
            }
        }

        Ok(())
    }

    pub fn get_accounts(&self) -> Vec<ClientAccount> {
        let mut accounts: Vec<ClientAccount> = self.accounts.values().cloned().collect();
        accounts.sort_by_key(|a| a.client);
        accounts
    }
}
