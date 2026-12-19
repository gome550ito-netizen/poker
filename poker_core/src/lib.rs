use rand::seq::SliceRandom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit {
    Spade,
    Heart,
    Diamond,
    Club,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PokerHand {
    RoyalStraightFlush,
    StraightFlush,
    FourOfAKind,
    FullHouse,
    Flush,
    Straight,
    ThreeOfAKind,
    TwoPair,
    OnePair,
    HighCard,
}

pub fn evaluate_hand(cards: &[Card; 5]) -> PokerHand {
    let mut ranks = cards.map(|card| rank_value(card.rank));
    ranks.sort_unstable();

    let is_flush = cards.iter().all(|card| card.suit == cards[0].suit);
    let is_royal = ranks == [10, 11, 12, 13, 14];
    let is_wheel = ranks == [2, 3, 4, 5, 14];
    let is_straight = is_royal || is_wheel || ranks.windows(2).all(|pair| pair[1] == pair[0] + 1);

    let mut rank_counts = [0; 15];
    for rank in ranks {
        rank_counts[rank as usize] += 1;
    }
    let mut counts: Vec<usize> = rank_counts.into_iter().filter(|&count| count > 0).collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));

    match (is_flush, is_straight, counts.as_slice()) {
        (true, _, _) if is_royal => PokerHand::RoyalStraightFlush,
        (true, true, _) => PokerHand::StraightFlush,
        (_, _, [4, 1]) => PokerHand::FourOfAKind,
        (_, _, [3, 2]) => PokerHand::FullHouse,
        (true, _, _) => PokerHand::Flush,
        (_, true, _) => PokerHand::Straight,
        (_, _, [3, 1, 1]) => PokerHand::ThreeOfAKind,
        (_, _, [2, 2, 1]) => PokerHand::TwoPair,
        (_, _, [2, 1, 1, 1]) => PokerHand::OnePair,
        _ => PokerHand::HighCard,
    }
}

fn rank_value(rank: Rank) -> u8 {
    match rank {
        Rank::Ace => 14,
        Rank::Two => 2,
        Rank::Three => 3,
        Rank::Four => 4,
        Rank::Five => 5,
        Rank::Six => 6,
        Rank::Seven => 7,
        Rank::Eight => 8,
        Rank::Nine => 9,
        Rank::Ten => 10,
        Rank::Jack => 11,
        Rank::Queen => 12,
        Rank::King => 13,
    }
}

#[derive(Debug)]
pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Self {
        let suits = [Suit::Spade, Suit::Heart, Suit::Diamond, Suit::Club];

        let ranks = [
            Rank::Ace,
            Rank::Two,
            Rank::Three,
            Rank::Four,
            Rank::Five,
            Rank::Six,
            Rank::Seven,
            Rank::Eight,
            Rank::Nine,
            Rank::Ten,
            Rank::Jack,
            Rank::Queen,
            Rank::King,
        ];

        let mut cards = Vec::with_capacity(52);

        for suit in suits {
            for rank in ranks {
                cards.push(Card { suit, rank });
            }
        }

        Self { cards }
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn shuffle(&mut self) {
        let mut rng = rand::rng();
        self.cards.shuffle(&mut rng);
    }

    pub fn draw(&mut self) -> Option<Card> {
        self.cards.pop()
    }
}

#[cfg(test)]
mod tests {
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
}
