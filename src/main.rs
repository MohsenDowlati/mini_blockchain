#[macro_use]
extern crate serde_derive;

use std::io;
use std::process;
use std::io::Write;

mod blockchain;
fn main() {
    let mut miner_address = String::new();
    let mut difficulty = String::new();
    let mut chioce = String::new();

    print!("Enter miner address: ");
    io::stdout().flush();
    io::stdin().read_line(&mut miner_address).expect("Failed to read line");
    print!("Enter difficulty: ");
    io::stdout().flush();
    io::stdin().read_line(&mut difficulty).expect("Failed to read line");

    let diff = difficulty.trim().parse::<u32>().expect("Please enter a valid number");

    println!("generating blockchain...");
    let mut chain = blockchain::Chain::new(miner_address.trim().to_string(), diff);

    loop {
        println!("MENU:");
        println!("1. Create new transaction");
        println!("2. Mine block");
        println!("3. Change difficulty");
        println!("4. Change Reward");
        println!("0. Exit");

        print!("Enter your choice: ");
        io::stdout().flush();
        chioce.clear();
        io::stdin().read_line(&mut chioce).expect("Failed to read line");
        println!("");

        match chioce.trim().parse().unwrap() {
            1 => {
                let mut sender = String::new();
                let mut reciever = String::new();
                let mut amount = String::new();

                print!("Enter sender address: ");
                io::stdout().flush();
                io::stdin().read_line(&mut sender).expect("Failed to read line");
                print!("Enter reciever address: ");
                io::stdout().flush();
                io::stdin().read_line(&mut reciever).expect("Failed to read line");
                print!("Enter amount: ");
                io::stdout().flush();
                io::stdin().read_line(&mut amount).expect("Failed to read line");

                let amt = amount.trim().parse::<f32>().expect("Please enter a valid number");

                let res = chain.new_transaction(sender.trim().to_string(), reciever.trim().to_string(), amt);
                if res {
                    println!("Transaction added successfully!");
                } else {
                    println!("Failed to add transaction.");
                }
            },
            2 => {
                println!("Generating new block...");
                let res = chain.generate_new_block();
                if res {
                    println!("Block generated successfully!");
                } else {
                    println!("Failed to generate block.");
                }
            },
            3 => {
                let mut new_diff = String::new();
                print!("Enter new difficulty: ");
                io::stdout().flush();
                io::stdin().read_line(&mut new_diff).expect("Failed to read line");
                let diff = new_diff.trim().parse::<u32>().expect("Please enter a valid number");
                let res = chain.update_difficulty(diff);
                if res {
                    println!("Difficulty updated successfully!");
                } else {
                    println!("Failed to update difficulty.");
                }
            },
            4 => {
                let mut new_reward = String::new();
                print!("Enter new reward: ");
                io::stdout().flush();
                io::stdin().read_line(&mut new_reward).expect("Failed to read line");
                let reward = new_reward.trim().parse::<f32>().expect("Please enter a valid number");
                let res = chain.update_reward(reward);
                if res {
                    println!("Reward updated successfully!");
                } else {
                    println!("Failed to update reward.");
                }
            },
            0 => {
                println!("Exiting...");
                process::exit(0);
            },
            _ => println!("Invalid choice, please try again.")
        }
    }

}
