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
