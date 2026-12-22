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
mod tests;
