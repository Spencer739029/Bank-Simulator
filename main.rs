use std::io;
use std::io::BufReader;
use std::fs::OpenOptions;
use std::env;
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize)]
struct Account {
    username: String,
    password: String,
    balance: f64,
}

fn main() {
    let mut accounts = load_accounts();
    let index = login_or_create(&mut accounts);

    loop {
        println!("\n=== Bank Menu ===");
        println!("1. Deposit");
        println!("2. Withdraw");
        println!("3. Show Balance");
        println!("4. Exit");
        println!("Choose an option:");

        let choice = get_user_input().trim().to_string();
        let account = &mut accounts[index];

        match choice.as_str() {
            "1" => {
                println!("Enter amount to deposit:");
                match get_amount() {
                    Ok(amount) => {
                        if amount > 0.0 {
                            account.balance += amount;
                            println!("✅ Deposited ${:.2}", amount);
                            save_accounts(&accounts);
                        } else {
                            println!("❌ Amount must be positive!");
                        }
                    }
                    Err(_) => println!("❌ Invalid amount format!"),
                }
            }
            "2" => {
                println!("Enter amount to withdraw:");
                match get_amount() {
                    Ok(amount) => {
                        if amount > 0.0 {
                            if amount <= account.balance {
                                account.balance -= amount;
                                println!("✅ Withdrew ${:.2}", amount);
                                save_accounts(&accounts);
                            } else {
                                println!("❌ Insufficient funds! Available: ${:.2}", account.balance);
                            }
                        } else {
                            println!("❌ Amount must be positive!");
                        }
                    }
                    Err(_) => println!("❌ Invalid amount format!"),
                }
            }
            "3" => {
                println!("💰 Current Balance: ${:.2}", account.balance);
            }
            "4" => {
                println!("👋 Goodbye!");
                save_accounts(&accounts);
                break;
            }
            _ => println!("❌ Invalid choice! Please select 1-4."),
        }
    }
}

fn load_accounts() -> Vec<Account> {
    match OpenOptions::new()
        .read(true)
        .create(true)
        .write(true)
        .open("accounts.json")
    {
        Ok(file) => {
            let reader = BufReader::new(file);
            match serde_json::from_reader(reader) {
                Ok(accounts) => {
                    let account_vec: Vec<Account> = accounts;
                    println!("📁 Loaded {} existing accounts", account_vec.len());
                    account_vec
                }
                Err(e) => {
                    println!("📁 No valid accounts data found ({}). Starting fresh.", e);
                    vec![]
                }
            }
        }
        Err(e) => {
            println!("📁 Could not open accounts file ({}). Starting fresh.", e);
            vec![]
        }
    }
}

fn save_accounts(accounts: &Vec<Account>) {
    let current_dir = env::current_dir().unwrap_or_else(|_| "unknown".into());
    println!("💾 Saving to: {:?}/accounts.json", current_dir);
    
    // Use OpenOptions to ensure proper file creation/truncation
    match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)  // This ensures the file is cleared before writing
        .open("accounts.json")
    {
        Ok(file) => {
            match serde_json::to_writer_pretty(file, accounts) {
                Ok(_) => println!("💾 Accounts saved successfully"),
                Err(e) => println!("⚠️ Failed to save accounts: {}", e),
            }
        }
        Err(e) => println!("⚠️ Cannot create/open accounts file: {}", e),
    }
}

fn login_or_create(accounts: &mut Vec<Account>) -> usize {
    loop {
        println!("\n=== Welcome to Rust Bank ===");
        println!("1. Login to existing account");
        println!("2. Create new account");
        println!("Choose an option:");

        let choice = get_user_input().trim().to_string();

        match choice.as_str() {
            "1" => {
                if accounts.is_empty() {
                    println!("❌ No accounts exist yet! Please create one first.");
                    continue;
                }
                
                loop {
                    println!("Username:");
                    let username = get_user_input().trim().to_string();
                    
                    println!("Password:");
                    let password = get_user_input().trim().to_string();

                    if let Some(index) = accounts.iter().position(|acc| {
                        acc.username == username && acc.password == password
                    }) {
                        println!("✅ Login successful! Welcome back, {}!", username);
                        return index;
                    } else {
                        println!("❌ Invalid credentials!");
                        println!("1. Try again");
                        println!("2. Go back to main menu");
                        println!("Choose:");
                        
                        let retry_choice = get_user_input().trim().to_string();
                        if retry_choice == "2" {
                            break;
                        }
                    }
                }
            }
            "2" => {
                println!("Enter new username:");
                let username = get_user_input().trim().to_string();
                
                if username.is_empty() {
                    println!("❌ Username cannot be empty!");
                    continue;
                }
                
                if accounts.iter().any(|acc| acc.username == username) {
                    println!("❌ Username '{}' already exists! Please choose another.", username);
                    continue;
                }
                
                println!("Enter new password:");
                let password = get_user_input().trim().to_string();
                
                if password.is_empty() {
                    println!("❌ Password cannot be empty!");
                    continue;
                }

                let account = Account { 
                    username: username.clone(), 
                    password, 
                    balance: 0.0 
                };
                
                accounts.push(account);
                println!("✅ Account created successfully! Welcome, {}!", username);
                save_accounts(accounts);
                return accounts.len() - 1;
            }
            _ => println!("❌ Invalid choice! Please select 1 or 2."),
        }
    }
}

fn get_user_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
}

fn get_amount() -> Result<f64, std::num::ParseFloatError> {
    let input = get_user_input();
    input.trim().parse::<f64>()
}