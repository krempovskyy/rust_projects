fn main() {
    let wallet1 = Wallet {
        owner: String::from("bilibasbis"),
        balance: 1488,
        is_active: true,
    };

    let wallet2 = Wallet {
        owner: String::from("Joomhiko"),
        balance: 228,
        is_active: false,
    };

    print_wallet(&wallet1);
    println!("can send: {}", can_send(&wallet1, 1000));

    print_wallet(&wallet2);
    println!("can send: {}", can_send(&wallet2, 1000));

}

#[derive(Debug)]
struct Wallet {
    owner: String,
    balance: u64,
    is_active: bool,
}

fn can_send(wallet: &Wallet, amount: u64) -> bool {
    wallet.is_active && wallet.balance >= amount
}

fn print_wallet(wallet: &Wallet) {
    println!("{wallet:#?}");
}
