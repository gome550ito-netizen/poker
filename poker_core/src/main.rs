use poker_core::Deck;

fn main() {
    let mut deck = Deck::new();

    deck.shuffle();

    println!("=== Poker ===");

    println!("\n場札:");
    for _ in 0..3 {
        let card = deck.draw().unwrap();
        println!("{:?}", card);
    }

    println!("\n手札:");
    for _ in 0..3 {
        let card = deck.draw().unwrap();
        println!("{:?}", card);
    }

    println!("\n山札の残り: {}枚", deck.len());
}
