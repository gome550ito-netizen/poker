use super::*;

fn card(suit: Suit, rank: Rank) -> Card {
    Card { suit, rank }
}

#[test]
fn test_evaluate_hand_royal_straight_flush() {
    let cards = [
        card(Suit::Spade, Rank::Ten),
        card(Suit::Spade, Rank::Jack),
        card(Suit::Spade, Rank::Queen),
        card(Suit::Spade, Rank::King),
        card(Suit::Spade, Rank::Ace),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::RoyalStraightFlush);
}

#[test]
fn test_evaluate_hand_straight_flush() {
    let cards = [
        card(Suit::Heart, Rank::Five),
        card(Suit::Heart, Rank::Six),
        card(Suit::Heart, Rank::Seven),
        card(Suit::Heart, Rank::Eight),
        card(Suit::Heart, Rank::Nine),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::StraightFlush);
}

#[test]
fn test_evaluate_hand_four_of_a_kind() {
    let cards = [
        card(Suit::Spade, Rank::Eight),
        card(Suit::Heart, Rank::Eight),
        card(Suit::Diamond, Rank::Eight),
        card(Suit::Club, Rank::Eight),
        card(Suit::Spade, Rank::Two),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::FourOfAKind);
}

#[test]
fn test_evaluate_hand_full_house() {
    let cards = [
        card(Suit::Spade, Rank::Queen),
        card(Suit::Heart, Rank::Queen),
        card(Suit::Diamond, Rank::Queen),
        card(Suit::Club, Rank::Two),
        card(Suit::Spade, Rank::Two),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::FullHouse);
}

#[test]
fn test_evaluate_hand_flush() {
    let cards = [
        card(Suit::Club, Rank::Two),
        card(Suit::Club, Rank::Five),
        card(Suit::Club, Rank::Seven),
        card(Suit::Club, Rank::Nine),
        card(Suit::Club, Rank::King),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::Flush);
}

#[test]
fn test_evaluate_hand_straight() {
    let cards = [
        card(Suit::Spade, Rank::Five),
        card(Suit::Heart, Rank::Six),
        card(Suit::Diamond, Rank::Seven),
        card(Suit::Club, Rank::Eight),
        card(Suit::Spade, Rank::Nine),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::Straight);
}

#[test]
fn test_evaluate_hand_three_of_a_kind() {
    let cards = [
        card(Suit::Spade, Rank::Four),
        card(Suit::Heart, Rank::Four),
        card(Suit::Diamond, Rank::Four),
        card(Suit::Club, Rank::Nine),
        card(Suit::Spade, Rank::King),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::ThreeOfAKind);
}

#[test]
fn test_evaluate_hand_two_pair() {
    let cards = [
        card(Suit::Spade, Rank::Five),
        card(Suit::Heart, Rank::Five),
        card(Suit::Diamond, Rank::Jack),
        card(Suit::Club, Rank::Jack),
        card(Suit::Spade, Rank::Ace),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::TwoPair);
}

#[test]
fn test_evaluate_hand_one_pair() {
    let cards = [
        card(Suit::Spade, Rank::Three),
        card(Suit::Heart, Rank::Three),
        card(Suit::Diamond, Rank::Six),
        card(Suit::Club, Rank::Nine),
        card(Suit::Spade, Rank::King),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::OnePair);
}

#[test]
fn test_evaluate_hand_high_card() {
    let cards = [
        card(Suit::Spade, Rank::Two),
        card(Suit::Heart, Rank::Five),
        card(Suit::Diamond, Rank::Seven),
        card(Suit::Club, Rank::Nine),
        card(Suit::Spade, Rank::King),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::HighCard);
}

#[test]
fn test_evaluate_hand_ace_high_straight() {
    let cards = [
        card(Suit::Spade, Rank::Ten),
        card(Suit::Heart, Rank::Jack),
        card(Suit::Diamond, Rank::Queen),
        card(Suit::Club, Rank::King),
        card(Suit::Spade, Rank::Ace),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::Straight);
}

#[test]
fn test_evaluate_hand_ace_low_straight() {
    let cards = [
        card(Suit::Spade, Rank::Ace),
        card(Suit::Heart, Rank::Two),
        card(Suit::Diamond, Rank::Three),
        card(Suit::Club, Rank::Four),
        card(Suit::Spade, Rank::Five),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::Straight);
}

#[test]
fn test_evaluate_hand_ace_does_not_wrap_around() {
    let cards = [
        card(Suit::Spade, Rank::King),
        card(Suit::Heart, Rank::Ace),
        card(Suit::Diamond, Rank::Two),
        card(Suit::Club, Rank::Three),
        card(Suit::Spade, Rank::Four),
    ];
    assert_eq!(evaluate_hand(&cards), PokerHand::HighCard);
}

#[test]
fn test_card_creation() {
    let card = Card {
        suit: Suit::Spade,
        rank: Rank::Ace,
    };

    assert_eq!(card.suit, Suit::Spade);
    assert_eq!(card.rank, Rank::Ace);
}

#[test]
fn test_card_copy() {
    let card1 = Card {
        suit: Suit::Heart,
        rank: Rank::King,
    };

    let card2 = card1;

    assert_eq!(card1, card2);
}

#[test]
fn test_deck_creation() {
    let deck = Deck::new();

    assert_eq!(deck.len(), 52);
    assert!(!deck.is_empty());
}

#[test]
fn test_deck_unique_cards() {
    let deck = Deck::new();

    for i in 0..deck.cards.len() {
        for j in (i + 1)..deck.cards.len() {
            assert_ne!(deck.cards[i], deck.cards[j]);
        }
    }
}

#[test]
fn test_deck_shuffle() {
    let mut deck = Deck::new();

    deck.shuffle();

    assert_eq!(deck.len(), 52);

    for i in 0..deck.cards.len() {
        for j in (i + 1)..deck.cards.len() {
            assert_ne!(deck.cards[i], deck.cards[j]);
        }
    }
}

#[test]
fn test_deck_draw() {
    let mut deck = Deck::new();

    let card = deck.draw();

    assert!(card.is_some());
    assert_eq!(deck.len(), 51);
}

#[test]
fn test_deck_draw_empty() {
    let mut deck = Deck::new();

    for _ in 0..52 {
        assert!(deck.draw().is_some());
    }

    assert!(deck.is_empty());
    assert_eq!(deck.draw(), None);
}

fn assert_game_cards_are_unique(game: &Game) {
    let cards: Vec<Card> = game
        .community_cards()
        .iter()
        .chain(game.hand().iter())
        .copied()
        .collect();

    for i in 0..cards.len() {
        for j in (i + 1)..cards.len() {
            assert_ne!(cards[i], cards[j]);
        }
    }
}

#[test]
fn test_game_deals_six_unique_cards() {
    let game = Game::new();

    assert_eq!(game.phase(), GamePhase::Exchange);
    assert_game_cards_are_unique(&game);
}

#[test]
fn test_game_can_exchange_one_to_three_cards() {
    for count in 1..=3 {
        let mut game = Game::new();
        let indices: Vec<usize> = (0..count).collect();

        assert_eq!(game.exchange(&indices), Ok(()));
        assert_eq!(game.phase(), GamePhase::Selection);
        assert_game_cards_are_unique(&game);
    }
}

#[test]
fn test_game_can_skip_exchange() {
    let mut game = Game::new();
    let remaining_before = game.deck.len();

    assert_eq!(game.skip_exchange(), Ok(()));
    assert_eq!(game.phase(), GamePhase::Selection);
    assert_eq!(game.deck.len(), remaining_before);
}

#[test]
fn test_game_cannot_exchange_twice() {
    let mut game = Game::new();

    assert_eq!(game.exchange(&[0]), Ok(()));
    assert_eq!(game.exchange(&[1]), Err(GameError::NotInExchangePhase));
}

#[test]
fn test_game_rejects_invalid_exchange_selection() {
    let mut game = Game::new();

    assert_eq!(game.exchange(&[]), Err(GameError::NoCardsSelected));
    assert_eq!(game.exchange(&[3]), Err(GameError::InvalidHandIndex(3)));
    assert_eq!(
        game.exchange(&[0, 0]),
        Err(GameError::DuplicateHandIndex(0))
    );
    assert_eq!(
        game.exchange(&[0, 1, 2, 3]),
        Err(GameError::TooManyCardsSelected)
    );
    assert_eq!(game.phase(), GamePhase::Exchange);
}

#[test]
fn test_game_evaluates_five_cards_after_discarding_one() {
    for excluded_index in 0..6 {
        let mut game = Game::new();
        game.skip_exchange().unwrap();

        let all_cards: Vec<Card> = game
            .community_cards()
            .iter()
            .chain(game.hand().iter())
            .copied()
            .collect();
        let expected_cards: Vec<Card> = all_cards
            .iter()
            .enumerate()
            .filter_map(|(index, &card)| (index != excluded_index).then_some(card))
            .collect();

        let result = game.evaluate_selection(excluded_index).unwrap();

        assert_eq!(game.phase(), GamePhase::Result);
        assert_eq!(game.result(), Some(result));
        assert_eq!(
            game.selected_cards().unwrap().as_slice(),
            expected_cards.as_slice()
        );
    }
}

#[test]
fn test_game_rejects_invalid_discard_selection() {
    let mut game = Game::new();

    assert_eq!(
        game.evaluate_selection(0),
        Err(GameError::NotInSelectionPhase)
    );
    game.skip_exchange().unwrap();
    assert_eq!(
        game.evaluate_selection(6),
        Err(GameError::InvalidDiscardIndex(6))
    );
    assert_eq!(game.phase(), GamePhase::Selection);
}
