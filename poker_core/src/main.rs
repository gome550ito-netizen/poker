use std::io::{self, Write};

use poker_core::{Card, Game};

fn main() {
    let mut game = Game::new();

    println!("=== Poker ===");
    println!("\n場札:");
    print_cards(game.community_cards());
    println!("\n手札:");
    print_cards(game.hand());

    loop {
        print!(
            "\n交換する手札の番号を入力してください (1〜3、複数はカンマ区切り。交換しない場合はEnter): "
        );
        io::stdout().flush().expect("failed to flush prompt");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read input");

        let trimmed = input.trim();
        if trimmed.is_empty() {
            game.skip_exchange()
                .expect("the game is in the exchange phase");
            println!("交換をスキップしました。");
            break;
        }

        let Some(indices) = parse_hand_indices(trimmed) else {
            println!("1〜3の番号をカンマ区切りで入力してください。");
            continue;
        };

        match game.exchange(&indices) {
            Ok(()) => {
                println!("交換後の手札:");
                print_cards(game.hand());
                break;
            }
            Err(error) => println!("入力を確認してください: {error:?}"),
        }
    }

    println!("\n交換後の場札:");
    print_cards(game.community_cards());
    println!("\n交換後の手札:");
    print_cards(game.hand());
}

fn parse_hand_indices(input: &str) -> Option<Vec<usize>> {
    input
        .split(',')
        .map(|part| {
            part.trim()
                .parse::<usize>()
                .ok()
                .and_then(|number| number.checked_sub(1))
        })
        .collect()
}

fn print_cards(cards: &[Card; 3]) {
    for (index, card) in cards.iter().enumerate() {
        println!("{}: {:?}", index + 1, card);
    }
}
