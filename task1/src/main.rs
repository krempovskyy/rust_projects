fn main() {
    let tx1 = Transaction {
        sender: String::from("Alice"),
        receiver: String::from("Bob"),
        amount: 100,
    };
    let tx2 = Transaction {
        sender: String::from("Alice"),
        receiver: String::from("Alice"),
        amount: 0,
    };  

    print_transaction(&tx1);
    println!("Valid: {}", is_valid(&tx1));
    println!(" ");
    print_transaction(&tx2);
    println!("Valid: {}", is_valid(&tx2));

}

struct Transaction {
    sender: String,
    receiver: String,
    amount: u64,
}

fn is_valid (trx: &Transaction) -> bool {
    trx.amount > 0 && trx.receiver != trx.sender
}

fn print_transaction (trx: &Transaction) {
    println!("Sender: {}", trx.sender);
    println!("Receiver: {}", trx.receiver);
    println!("Amount: {}", trx.amount);
}