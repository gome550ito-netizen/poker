use std::io::{self, Write};

use poker_core::{Card, Game, PokerHand};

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
            Ok(()) => break,
            Err(error) => println!("入力を確認してください: {error:?}"),
        }
    }

    println!("\n場札:");
    print_cards(game.community_cards());
    println!("\n交換後の手札:");
    print_cards(game.hand());

    loop {
        println!("\n場札と手札の番号:");
        print_six_cards(game.community_cards(), game.hand());
        print!("\n不要なカードの番号 (1〜6): ");
        io::stdout().flush().expect("failed to flush prompt");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read input");

        let Some(number) = input.trim().parse::<usize>().ok() else {
            println!("1〜6の番号を入力してください。");
            continue;
        };
        let Some(index) = number.checked_sub(1) else {
            println!("1〜6の番号を入力してください。");
            continue;
        };

        match game.evaluate_selection(index) {
            Ok(result) => {
                println!("\n選択した5枚:");
                print_five_cards(game.selected_cards().expect("cards were selected"));
                println!("\n成立した役: {}", role_name(result));
                break;
            }
            Err(error) => println!("カード選択に失敗しました: {error:?}"),
        }
    }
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

fn print_six_cards(community_cards: &[Card; 3], hand: &[Card; 3]) {
    for (index, card) in community_cards.iter().chain(hand.iter()).enumerate() {
        println!("{}: {:?}", index + 1, card);
    }
}

fn print_five_cards(cards: &[Card; 5]) {
    for (index, card) in cards.iter().enumerate() {
        println!("{}: {:?}", index + 1, card);
    }
}

fn role_name(hand: PokerHand) -> &'static str {
    match hand {
        PokerHand::RoyalStraightFlush => "ロイヤルストレートフラッシュ",
        PokerHand::StraightFlush => "ストレートフラッシュ",
        PokerHand::FourOfAKind => "フォーカード",
        PokerHand::FullHouse => "フルハウス",
        PokerHand::Flush => "フラッシュ",
        PokerHand::Straight => "ストレート",
        PokerHand::ThreeOfAKind => "スリーカード",
        PokerHand::TwoPair => "ツーペア",
        PokerHand::OnePair => "ワンペア",
        PokerHand::HighCard => "ハイカード",
    }
}
