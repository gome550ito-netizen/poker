use std::cell::RefCell;

use poker_core::{Card, Game, GamePhase, PokerHand, Rank, Suit};
use wasm_bindgen::{JsCast, closure::Closure, prelude::*};
use web_sys::{Document, Element, Event};

struct AppState {
    game: Game,
    selected_hand: [bool; 3],
    excluded_card: Option<usize>,
}

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    static HANDLERS: RefCell<Vec<Closure<dyn FnMut(Event)>>> = const { RefCell::new(Vec::new()) };
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("window is unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("document is unavailable"))?;

    APP.with(|app| {
        *app.borrow_mut() = Some(AppState {
            game: Game::new(),
            selected_hand: [false; 3],
            excluded_card: None,
        });
    });

    append_card_buttons(&document, "community-cards", 0..3)?;
    append_card_buttons(&document, "hand-cards", 3..6)?;
    attach_control_handlers(&document)?;
    render(&document)?;

    Ok(())
}

fn append_card_buttons(
    document: &Document,
    target_id: &str,
    indices: std::ops::Range<usize>,
) -> Result<(), JsValue> {
    let target = get_element(document, target_id)?;

    for index in indices {
        let button = document.create_element("button")?;
        button.set_attribute("type", "button")?;
        button.set_id(&format!("card-{index}"));
        target.append_child(&button)?;
        retain_click_handler(&button, move |_| select_card(index))?;
    }

    Ok(())
}

fn attach_control_handlers(document: &Document) -> Result<(), JsValue> {
    let exchange_button = get_element(document, "exchange-button")?;
    retain_click_handler(&exchange_button, |_| exchange_selected_cards())?;

    let skip_button = get_element(document, "skip-exchange-button")?;
    retain_click_handler(&skip_button, |_| skip_exchange())?;

    let evaluate_button = get_element(document, "evaluate-button")?;
    retain_click_handler(&evaluate_button, |_| evaluate_selection())?;

    let next_game_button = get_element(document, "next-game-button")?;
    retain_click_handler(&next_game_button, |_| start_next_game())?;

    Ok(())
}

fn retain_click_handler<F>(element: &Element, callback: F) -> Result<(), JsValue>
where
    F: FnMut(Event) + 'static,
{
    let closure = Closure::wrap(Box::new(callback) as Box<dyn FnMut(Event)>);
    element.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())?;
    HANDLERS.with(|handlers| handlers.borrow_mut().push(closure));
    Ok(())
}

fn select_card(index: usize) {
    APP.with(|app| {
        if let Some(state) = app.borrow_mut().as_mut() {
            match state.game.phase() {
                GamePhase::Exchange if index >= 3 => {
                    state.selected_hand[index - 3] = !state.selected_hand[index - 3];
                }
                GamePhase::Selection => state.excluded_card = Some(index),
                GamePhase::Exchange | GamePhase::Result => {}
            }
        }
    });

    render_current_document();
}

fn exchange_selected_cards() {
    let result = APP.with(|app| {
        let mut app = app.borrow_mut();
        let state = app.as_mut().expect("game state is initialized");
        let indices: Vec<usize> = state
            .selected_hand
            .iter()
            .enumerate()
            .filter_map(|(index, selected)| selected.then_some(index))
            .collect();
        state.game.exchange(&indices)
    });

    match result {
        Ok(()) => APP.with(|app| {
            let mut app = app.borrow_mut();
            let state = app.as_mut().expect("game state is initialized");
            state.selected_hand = [false; 3];
            state.excluded_card = None;
        }),
        Err(error) => set_status(&format!("交換できませんでした: {error:?}")),
    }

    render_current_document();
}

fn skip_exchange() {
    let result = APP.with(|app| {
        app.borrow_mut()
            .as_mut()
            .expect("game state is initialized")
            .game
            .skip_exchange()
    });

    if let Err(error) = result {
        set_status(&format!("交換をスキップできませんでした: {error:?}"));
    }

    render_current_document();
}

fn evaluate_selection() {
    let result = APP.with(|app| {
        let mut app = app.borrow_mut();
        let state = app.as_mut().expect("game state is initialized");
        let Some(excluded_card) = state.excluded_card else {
            return None;
        };
        Some(state.game.evaluate_selection(excluded_card))
    });

    match result {
        Some(Ok(_)) => render_current_document(),
        Some(Err(error)) => set_status(&format!("役を判定できませんでした: {error:?}")),
        None => set_status("不要なカードを1枚選択してください。"),
    }
}

fn start_next_game() {
    APP.with(|app| {
        let mut app = app.borrow_mut();
        let state = app.as_mut().expect("game state is initialized");
        state.game = Game::new();
        state.selected_hand = [false; 3];
        state.excluded_card = None;
    });

    render_current_document();
}

fn render_current_document() {
    if let Some(document) = current_document()
        && let Err(error) = render(&document)
    {
        set_status(&format!("画面を更新できませんでした: {error:?}"));
    }
}

fn render(document: &Document) -> Result<(), JsValue> {
    let (cards, phase, selected_hand, excluded_card) = APP.with(|app| {
        let app = app.borrow();
        let state = app.as_ref().expect("game state is initialized");
        (
            game_cards(&state.game),
            state.game.phase(),
            state.selected_hand,
            state.excluded_card,
        )
    });

    for (index, card) in cards.into_iter().enumerate() {
        let button = get_element(document, &format!("card-{index}"))?;
        let class = match phase {
            GamePhase::Exchange if index >= 3 && selected_hand[index - 3] => " selected",
            GamePhase::Selection if excluded_card == Some(index) => " discarded",
            _ => "",
        };
        button.set_class_name(&format!("card {}{class}", suit_class(card.suit)));
        button.set_text_content(Some(&format_card(&card)));
        set_disabled(
            &button,
            phase == GamePhase::Result || (phase == GamePhase::Exchange && index < 3),
        )?;
    }

    let game_board = get_element(document, "game-board")?;
    let exchange_controls = get_element(document, "exchange-controls")?;
    let selection_controls = get_element(document, "selection-controls")?;
    let result_area = get_element(document, "result-area")?;
    let exchange_button = get_element(document, "exchange-button")?;
    let skip_button = get_element(document, "skip-exchange-button")?;
    let evaluate_button = get_element(document, "evaluate-button")?;

    set_hidden(&game_board, phase == GamePhase::Result)?;
    set_hidden(&exchange_controls, phase != GamePhase::Exchange)?;
    set_hidden(&selection_controls, phase != GamePhase::Selection)?;
    set_hidden(&result_area, phase != GamePhase::Result)?;
    set_hidden(&exchange_button, false)?;
    set_hidden(&skip_button, phase != GamePhase::Exchange)?;
    set_disabled(
        &exchange_button,
        !selected_hand.iter().any(|&selected| selected),
    )?;
    set_disabled(&evaluate_button, excluded_card.is_none())?;

    match phase {
        GamePhase::Exchange => set_status("手札を選択して交換するか、交換せずに進んでください。"),
        GamePhase::Selection => {
            set_status("場札と手札 から不要なカードを1枚選択し、役判定 を押してください。")
        }
        GamePhase::Result => {
            set_status("");
            render_result(document)?;
        }
    }

    Ok(())
}

fn render_result(document: &Document) -> Result<(), JsValue> {
    let (selected_cards, result) = APP.with(|app| {
        let app = app.borrow();
        let game = &app.as_ref().expect("game state is initialized").game;
        (
            *game
                .selected_cards()
                .expect("result phase has selected cards"),
            game.result(),
        )
    });
    let cards_element = get_element(document, "result-cards")?;
    cards_element.set_text_content(None);

    for card in selected_cards {
        let element = document.create_element("span")?;
        element.set_class_name(&format!("card {}", suit_class(card.suit)));
        element.set_text_content(Some(&format_card(&card)));
        cards_element.append_child(&element)?;
    }

    let role_element = get_element(document, "result-role")?;
    role_element.set_text_content(result.map(role_name));

    Ok(())
}

fn game_cards(game: &Game) -> [Card; 6] {
    [
        game.community_cards()[0],
        game.community_cards()[1],
        game.community_cards()[2],
        game.hand()[0],
        game.hand()[1],
        game.hand()[2],
    ]
}

fn current_document() -> Option<Document> {
    web_sys::window()?.document()
}

fn get_element(document: &Document, id: &str) -> Result<Element, JsValue> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("element #{id} is missing")))
}

fn set_hidden(element: &Element, hidden: bool) -> Result<(), JsValue> {
    if hidden {
        element.set_attribute("hidden", "")
    } else {
        element.remove_attribute("hidden")
    }
}

fn set_disabled(element: &Element, disabled: bool) -> Result<(), JsValue> {
    if disabled {
        element.set_attribute("disabled", "")
    } else {
        element.remove_attribute("disabled")
    }
}

fn set_status(message: &str) {
    if let Some(document) = current_document()
        && let Ok(status) = get_element(&document, "game-status")
    {
        status.set_text_content(Some(message));
    }
}

fn suit_class(suit: Suit) -> &'static str {
    match suit {
        Suit::Spade => "suit-spade",
        Suit::Heart => "suit-heart",
        Suit::Diamond => "suit-diamond",
        Suit::Club => "suit-club",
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
