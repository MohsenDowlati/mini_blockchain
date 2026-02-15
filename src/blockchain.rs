extern crate time;
extern crate serde;
extern crate serde_json;
extern crate sha2;

use serde_derive::Serialize;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use std::fmt::Write;

#[derive(Debug, Clone, Serialize)]
struct Transaction {
    sender: String,
    reciever: String,
    amount: f32
}

#[derive(Debug, Serialize)]
pub struct Blockheader {
    timestamp: i64,
    nonce: u32,
    pre_hash: String,
    merkle: String,
    difficulty: u32
}

#[derive(Debug)]
pub struct Block {
    header: Blockheader,
    count: u32,
    transactions: Vec<Transaction>
}

pub struct Chain {
    chain: Vec<Block>,
    current_transaction: Vec<Transaction>,
    difficulty: u32,
    miner_address: String,
    reward: f32
}

impl Chain {
    pub fn new(miner_address: String, difficulty: u32) -> Chain {
        let mut chain = Chain {
            chain: Vec::new(),
            current_transaction: Vec::new(),
            difficulty,
            miner_address,
            reward: 100.0
        };
        
        chain.generate_new_block();
        chain
    }

    pub fn new_transaction(&mut self, sender: String, reciever: String, amount: f32) -> bool {
        self.current_transaction.push(Transaction {
            sender,
            reciever,
            amount
        });

        true
    }

    pub fn last_hash(&self) -> String {
        let block = match self.chain.last() {
            Some(block) => block,
            None => return String::from_utf8(vec![48; 64]).unwrap()
        };
        Chain::hash(&block.header)
    }

    pub fn update_difficulty(&mut self, difficulty: u32) -> bool {
        self.difficulty = difficulty;
        true
    }

    pub fn update_reward(&mut self, reward: f32) -> bool {
        self.reward = reward;
        true
    }

    pub fn generate_new_block(&mut self) -> bool {
        let header = Blockheader {
            timestamp: OffsetDateTime::now_utc().unix_timestamp(),
            nonce: 0,
            pre_hash: self.last_hash(),
            merkle: String::new(),
            difficulty: self.difficulty
        };

        let reward_transaction = Transaction {
            sender: String::from("Root"),
            reciever: self.miner_address.clone(),
            amount: self.reward
        };

        let mut block = Block {
            header,
            count: 0,
            transactions: Vec::new()
        };

        block.transactions.push(reward_transaction);
        block.transactions.append(&mut self.current_transaction);
        block.count = block.transactions.len() as u32;
        block.header.merkle = Chain::get_merkle(&block.transactions);

        Chain::proof_of_work(&mut block.header);

        println!("New block generated: {:?}", &block);
        self.chain.push(block);
        true

    }

    fn get_merkle(current_transactions: &Vec<Transaction>) -> String {
        let mut hash_vec = Vec::new();
        for transaction in current_transactions {
            let hash = Chain::hash(transaction);
            hash_vec.push(hash);
        }

        if hash_vec.len() % 2 == 1 {
            hash_vec.push(hash_vec.last().cloned().unwrap());
        }

        while hash_vec.len() > 1 {
            let mut h1 = hash_vec.remove(0);
            let mut h2 = hash_vec.remove(0);
            h1.push_str(&mut h2);
            let hash = Chain::hash(&h1);
            hash_vec.push(hash);
        }

        hash_vec.pop().unwrap()
    }

    pub fn proof_of_work(header: &mut Blockheader) {
        loop {
            let hash = Chain::hash(header);
            let slice = &hash[0..header.difficulty as usize];
            match slice.parse::<u32>() {
                Ok(val) => {
                    if val != 0 {
                        header.nonce += 1;
                    } else {
                        println!("Block hash: {}", hash);
                        break;
                    }
                },
                Err(_) => {
                    header.nonce += 1;
                    continue;
                } 
            };
        }
    }

    pub fn hash<T: serde::Serialize>(item: &T) -> String {
        let json = serde_json::to_string(&item).unwrap();
        let mut hasher = Sha256::new();
        hasher.update(json.as_bytes());
        let result = hasher.finalize();
        let vec_res = result.to_vec();
        Chain::hex_to_string(vec_res.as_slice())
    }

    pub fn hex_to_string(vec: &[u8]) -> String {
        let mut hash_string = String::new();
        for byte in vec {
            write!(&mut hash_string, "{:x}", byte).expect("unable to write");
        }
        hash_string
    }
}
