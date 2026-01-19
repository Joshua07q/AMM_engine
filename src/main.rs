use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Debug)]
pub struct Pool{
    pub reserve_one: u128,
    pub reserve_two: u128,
    pub fee_bps: u128,
}

impl Pool { 
    pub fn new(reserve_one: u128, reserve_two: u128) -> Self {
      Self {
          reserve_one,
          reserve_two,
            fee_bps: 30,
      }
 } 
    fn swap(input_reserve: &mut u128, output_reserve: &mut u128, amount_in: u128, fee_bps: u128) -> u128 {
     let amount_in_with_fee = amount_in * (10000 - fee_bps) / 10000;
        let numerator = amount_in_with_fee * *output_reserve;
        let denominator = *input_reserve + amount_in_with_fee;

        let amount_out = numerator / denominator;
        *input_reserve += amount_in;
        *output_reserve -= amount_out;
        amount_out
    }
   pub fn swap_one_for_two(&mut self, amount_in: u128) -> u128 {
            Pool::swap(&mut self.reserve_one, &mut self.reserve_two, amount_in, self.fee_bps)
   }
    pub fn swap_two_for_one(&mut self, amount_in: u128) -> u128 {
            Pool::swap(&mut self.reserve_two, &mut self.reserve_one, amount_in, self.fee_bps)
    }
}

#[derive(Debug)]

pub struct Wallet {
    pub balances: HashMap<String, u128>,
}

impl Wallet {
    pub fn new() -> Self {
        Self {
            balances: HashMap::new(),
        }
    }

    pub fn deposit(&mut self, token: String, amount: u128) {
        let entry = self.balances.entry(token).or_insert(0);
        *entry += amount;
    }

    pub fn withdraw(&mut self, token: String, amount: u128) -> Result<(), &'static str> {
        if let Some(balance) = self.balances.get_mut(&token) {
            if *balance >= amount {
                *balance -= amount;
                return Ok(());
            }
        }
        Err("Insufficient balance")
    }
    pub fn balance_of(&self, token: &String) -> u128 {
        *self.balances.get(token).unwrap_or(&0)
    }
}

fn wallet_swap_one_for_two(wallet: &mut Wallet, pool: &mut Pool, amount_in: u128) -> Result<u128, &'static str> {
    wallet.withdraw("TokenOne".to_string(), amount_in)?;
    let amount_out = pool.swap_one_for_two(amount_in);
    wallet.deposit("TokenTwo".to_string(), amount_out);
    Ok(amount_out)
}

fn wallet_swap_two_for_one(wallet: &mut Wallet, pool: &mut Pool, amount_in: u128) -> Result<u128, &'static str> {
    wallet.withdraw("TokenTwo".to_string(), amount_in)?;
    let amount_out = pool.swap_two_for_one(amount_in);
    wallet.deposit("TokenOne".to_string(), amount_out);
    Ok(amount_out)
}
fn input_reader (prompt: &str) -> u128{
    io::stdout().flush().unwrap();
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read amount");
    let amount_in = input.trim().parse().expect("Invalid u128");
    amount_in
}
fn main() {
    let mut pool = Pool::new(1_000_000, 1_000_000);

    let mut wallet = Wallet::new();

    wallet.deposit("TokenOne".to_string(), 100_000);
    wallet.deposit("TokenTwo".to_string(), 100_000);

    println!("--- INITIAL STATE ---");
    println!("Wallet: {:?}", wallet);
    println!("Initial pool: {:?}", pool);

    let a = input_reader("Enter value of token A to swap:");

    let b = input_reader("Enter value of token B to swap:");

    let amount_out_one = wallet_swap_one_for_two(&mut wallet, &mut pool, a).unwrap();
    println!("Swapped 10,000 of token one for {} of token two", amount_out_one);

    let amount_out_two = wallet_swap_two_for_one(&mut wallet, &mut pool, b).unwrap();
    println!("Swapped 20,000 of token two for {} of token one", amount_out_two);

    println!("--- FINAL STATE ---");
    println!("Wallet: {:?}", wallet);
    println!("Final pool: {:?}", pool);
}