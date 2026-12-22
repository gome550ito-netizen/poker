use std::cell::RefCell;

use poker_core::{Card, Game, GamePhase, Rank, Suit};
use wasm_bindgen::{JsCast, closure::Closure, prelude::*};
use web_sys::{Document, Element, Event};

struct AppState {
    game: Game,
    selected_hand: [bool; 3],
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
    let game = Game::new();

    APP.with(|app| {
        *app.borrow_mut() = Some(AppState {
            game,
            selected_hand: [false; 3],
        });
    });

    append_community_cards(&document)?;
    append_hand_cards(&document)?;
    attach_control_handlers(&document)?;
    render_phase(&document)?;

    Ok(())
}

fn append_community_cards(document: &Document) -> Result<(), JsValue> {
    let cards = APP.with(|app| {
        *app.borrow()
            .as_ref()
            .expect("game state is initialized")
            .game
            .community_cards()
    });
    let target = get_element(document, "community-cards")?;

    for card in cards {
        let element = document.create_element("span")?;
        element.set_class_name(&format!("card {}", suit_class(card.suit)));
        element.set_text_content(Some(&format_card(&card)));
        target.append_child(&element)?;
    }

    Ok(())
}

fn append_hand_cards(document: &Document) -> Result<(), JsValue> {
    let cards = APP.with(|app| {
        *app.borrow()
            .as_ref()
            .expect("game state is initialized")
            .game
            .hand()
    });
    let target = get_element(document, "hand-cards")?;

    for (index, card) in cards.into_iter().enumerate() {
        let button = document.create_element("button")?;
        button.set_attribute("type", "button")?;
        button.set_id(&format!("hand-card-{index}"));
        target.append_child(&button)?;
        update_hand_card(document, index, card, false)?;

        retain_click_handler(&button, move |_| toggle_hand_selection(index))?;
    }

    Ok(())
}

fn attach_control_handlers(document: &Document) -> Result<(), JsValue> {
    let exchange_button = get_element(document, "exchange-button")?;
    retain_click_handler(&exchange_button, |_| exchange_selected_cards())?;

    let skip_button = get_element(document, "skip-exchange-button")?;
    retain_click_handler(&skip_button, |_| skip_exchange())?;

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

fn toggle_hand_selection(index: usize) {
    APP.with(|app| {
        if let Some(state) = app.borrow_mut().as_mut()
            && state.game.phase() == GamePhase::Exchange
        {
            state.selected_hand[index] = !state.selected_hand[index];
        }
    });

    if let Some(document) = current_document() {
        let _ = render_hand_cards(&document);
        let _ = render_phase(&document);
    }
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
        Ok(()) => APP.with(|app| app.borrow_mut().as_mut().unwrap().selected_hand = [false; 3]),
        Err(error) => set_status(&format!("交換できませんでした: {error:?}")),
    }

    if let Some(document) = current_document() {
        let _ = render_hand_cards(&document);
        let _ = render_phase(&document);
    }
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

    if let Some(document) = current_document() {
        let _ = render_phase(&document);
    }
}

fn render_hand_cards(document: &Document) -> Result<(), JsValue> {
    let (cards, selected) = APP.with(|app| {
        let app = app.borrow();
        let state = app.as_ref().expect("game state is initialized");
        (*state.game.hand(), state.selected_hand)
    });

    for (index, card) in cards.into_iter().enumerate() {
        update_hand_card(document, index, card, selected[index])?;
    }

    Ok(())
}

fn update_hand_card(
    document: &Document,
    index: usize,
    card: Card,
    selected: bool,
) -> Result<(), JsValue> {
    let button = get_element(document, &format!("hand-card-{index}"))?;
    let selected_class = if selected { " selected" } else { "" };
    button.set_class_name(&format!("card {}{selected_class}", suit_class(card.suit)));
    button.set_text_content(Some(&format_card(&card)));
    Ok(())
}

fn render_phase(document: &Document) -> Result<(), JsValue> {
    let (phase, selected_count) = APP.with(|app| {
        let app = app.borrow();
        let state = app.as_ref().expect("game state is initialized");
        (
            state.game.phase(),
            state
                .selected_hand
                .iter()
                .filter(|&&selected| selected)
                .count(),
        )
    });

    let exchange_button = get_element(document, "exchange-button")?;
    let skip_button = get_element(document, "skip-exchange-button")?;
    let in_exchange = phase == GamePhase::Exchange;
    set_hidden(&exchange_button, !in_exchange)?;
    set_hidden(&skip_button, !in_exchange)?;
    set_disabled(&exchange_button, selected_count == 0)?;

    for index in 0..3 {
        let button = get_element(document, &format!("hand-card-{index}"))?;
        set_disabled(&button, !in_exchange)?;
    }

    let status = match phase {
        GamePhase::Exchange => "手札を選択して交換するか、交換せずに進んでください。",
        GamePhase::Selection => "交換フェーズが終了しました。次は不要なカードを選択します。",
        GamePhase::Result => "役判定が完了しました。",
    };
    set_status(status);

    Ok(())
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
