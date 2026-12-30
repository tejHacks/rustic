//! title: Modules and privacy
//! stage: Going deeper
//! react: `mod` is a file and `pub` is `export`. Fields are private too, so outside code can't break your rules.
//! try: Write `account.balance = 1_000_000;` in `main`.
//! try: Add a `pub fn transfer(from: &mut Account, to: &mut Account, amount: u64)`.
//!
//! Modules group code. Everything is private unless it's marked `pub`, including struct
//! fields.
//!
//! In a bigger project each module is its own file: `mod bank;` loads `bank.rs`. A package is
//! called a crate, and `cargo add serde` is Rust's `npm install`.

mod bank {
    #[derive(Debug)]
    pub struct Account {
        pub owner: String,
        balance: u64, // private: only this module can touch it
    }

    impl Account {
        pub fn open(owner: &str) -> Self {
            Account { owner: owner.to_string(), balance: 0 }
        }
        pub fn deposit(&mut self, amount: u64) {
            self.balance += amount;
        }
        pub fn withdraw(&mut self, amount: u64) -> Result<u64, String> {
            self.balance = self.balance.checked_sub(amount).ok_or_else(|| self::rules::refuse(amount))?;
            Ok(self.balance)
        }
    }

    mod rules {
        pub fn refuse(amount: u64) -> String {
            format!("not enough money for {amount}")
        }
    }
}

use bank::Account;

fn main() {
    let mut account = Account::open("Ada");
    account.deposit(500);
    println!("{:?}", account.withdraw(200));
    println!("{:?}", account.withdraw(900));
    println!("{} is safe: {account:?}", account.owner);
}
