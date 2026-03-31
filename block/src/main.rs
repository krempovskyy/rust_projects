fn main() {
    let block1 = Block{
        index: 0,
        data: String::from("Novemba 28th"),
        prev_hash: String::from("14882285269"),
        hash: String::from("0"),
    };

    let block2 = Block{
        index: 1,
        data: String::from("Novemba 28th"),
        prev_hash: String::from("14882285269"),
        hash: String::from("345345643"),
    };

    println!( " {} ", block1.is_genesis());
    println!( " {} ", block2.is_genesis());
}

#[derive(Debug)]
struct Block {
    index: u32,
    data: String,
    prev_hash: String,
    hash: String,
}

impl Block {
    fn is_genesis(&self) -> bool {
        self.index == 0
    }

    fn print_block(&self) {
        println!("{self:#?}");
    }
    
}
