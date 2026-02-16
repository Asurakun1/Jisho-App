use crate::{
    action::Action,
    components::exit::{Exit, EXIT_MENU},
    main_window::{MainWindow, Menu, MENU},
    state::AppState,
};

use crate::state::ViewState;
use gloo_events::EventListener;
use wasm_bindgen::prelude::*;
use web_sys::window;
use yew::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[component]
pub fn App() -> Html {
    let app_state = use_reducer(|| AppState {
        active_view: crate::state::ViewState::ExitConfirmation,
        selection_index: 0,
        exit_requested: false,
    });

    //Keyboard driver
    use_keyboard_driver(app_state.clone());

    //Mouse Driver
    let on_select = {
        let dispatcher = app_state.dispatcher();
        Callback::from(move |item: Menu| {
            if let Some(index) = MENU.iter().position(|&m| m == item) {
                dispatcher.dispatch(Action::SetHoverIndex(index));
                dispatcher.dispatch(Action::Select);
            }
        })
    };

    let on_select_2 = {
        let dispatcher = app_state.dispatcher();
        Callback::from(move |item: crate::components::exit::ExitOptions| {
            if let Some(index) = EXIT_MENU.iter().position(|&m| m == item) {
                dispatcher.dispatch(Action::SetHoverIndex(index));
                dispatcher.dispatch(Action::Select);
            }
        })
    };

    /*
     * Side effect handler
     */
    {
        let app_state = app_state.clone();
        use_effect_with(app_state.exit_requested, move |exit_requested| {
            if *exit_requested {
                wasm_bindgen_futures::spawn_local(async {
                    invoke("quit_app", JsValue::NULL).await;
                });
            }
            move || {}
        });
    }
    let current_menu_item = MENU[app_state.selection_index];

    html!(
        <div class="relative flex w-screen h-screen bg-black text-green-500 drop-shadow-[0_0_5px_rgba(34,197,94,0.8)]">
            if app_state.active_view == ViewState::MainMenu{
            //left side
                <MainWindow selector={current_menu_item} on_select={on_select}/>
            //right side
                <div class="w-[67%] border-2 text-2xl font-bold p-[1%]">{"Right hand side"}</div>
            }else if app_state.active_view == ViewState::ExitConfirmation{
                <Exit selector={EXIT_MENU[app_state.selection_index]} on_select={on_select_2}/>
            }

        </div>

    )
}

/*
 * Keyboard driver hook
 */
#[hook]
fn use_keyboard_driver(dispatcher: UseReducerHandle<AppState>) {
    use_effect(move || {
        let window = window().expect("Window not found");
        let listener = EventListener::new(&window, "keydown", move |event| {
            let event = event.dyn_ref::<web_sys::KeyboardEvent>().unwrap();

            //Harwdare abstraction: Map Key -> Action
            let action = match event.key().as_str() {
                "w" | "W" | "ArrowUp" => Some(Action::NavigateUp),
                "s" | "S" | "ArrowDown" => Some(Action::NavigateDown),
                " " | "Enter" => Some(Action::Select),
                "Escape" | "Backspace" => Some(Action::Back),
                _ => None,
            };

            //Dispatch to the kernel
            if let Some(act) = action {
                dispatcher.dispatch(act);
            }
        });
        move || drop(listener)
    })
}
