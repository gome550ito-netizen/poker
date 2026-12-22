use poker_core::{Card, Game, Rank, Suit};
use wasm_bindgen::prelude::*;
use web_sys::Document;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("window is unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("document is unavailable"))?;
    let game = Game::new();

    append_cards(&document, "community-cards", game.community_cards())?;
    append_cards(&document, "hand-cards", game.hand())?;

    Ok(())
}

fn append_cards(document: &Document, target_id: &str, cards: &[Card; 3]) -> Result<(), JsValue> {
    let target = document
        .get_element_by_id(target_id)
        .ok_or_else(|| JsValue::from_str("card display element is missing"))?;

    for card in cards {
        let element = document.create_element("span")?;
        element.set_class_name(&format!("card {}", suit_class(card.suit)));
        element.set_text_content(Some(&format_card(card)));
        target.append_child(&element)?;
    }

    Ok(())
}

fn suit_class(suit: Suit) -> &'static str {
    match suit {
        Suit::Spade => "suit-spade",
        Suit::Club => "suit-club",
        Suit::Heart => "suit-heart",
        Suit::Diamond => "suit-diamond",
    }
}

fn format_card(card: &Card) -> String {
    let suit = match card.suit {
        Suit::Spade => "♠",
        Suit::Heart => "♥",
        Suit::Diamond => "♦",
        Suit::Club => "♣",
    };
    let rank = match card.rank {
        Rank::Ace => "A",
        Rank::Two => "2",
        Rank::Three => "3",
        Rank::Four => "4",
        Rank::Five => "5",
        Rank::Six => "6",
        Rank::Seven => "7",
        Rank::Eight => "8",
        Rank::Nine => "9",
        Rank::Ten => "10",
        Rank::Jack => "J",
        Rank::Queen => "Q",
        Rank::King => "K",
    };

    format!("{suit} {rank}")
}
