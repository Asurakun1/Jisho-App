use yew::Reducible;

use super::action::Action;
use crate::{
    components::exit::{ExitOptions, EXIT_MENU},
    main_window::{Menu, MENU},
};

#[derive(Debug, PartialEq, Clone)]
pub struct AppState {
    pub active_view: ViewState,
    pub selection_index: usize,
    pub exit_requested: bool,
}

#[derive(Debug, PartialEq, Clone)]
pub enum ViewState {
    MainMenu,
    ExitConfirmation,
}

impl Reducible for AppState {
    type Action = Action;
    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let current_view = &self.active_view;
        let current_idx = self.selection_index;

        /*
         * This is the main menu of the entire program
         * This MAIN MENU allows us to traverse between different states depending on the program
         * You can either force exit from closing the application
         * or gracefully shutdown by going to the EXIT MENU PROTOCL
         */
        let next_state = match (current_view, action) {
            (ViewState::MainMenu, Action::NavigateUp) => {
                let new_idx = upper_bound(current_idx, MENU.len());
                AppState {
                    selection_index: new_idx,
                    ..(*self).clone()
                }
            }
            (ViewState::MainMenu, Action::NavigateDown) => {
                let new_idx = lower_bound(current_idx, MENU.len());
                AppState {
                    selection_index: new_idx,
                    ..(*self).clone()
                }
            }

            //Mouse Hover over index
            (_, Action::SetHoverIndex(idx)) => AppState {
                selection_index: idx,
                ..(*self).clone()
            },

            //Selection logic shared by mouse and keyboard
            (ViewState::MainMenu, Action::Select) => {
                let selected_item = MENU[current_idx];
                match selected_item {
                    Menu::Exit => AppState {
                        active_view: ViewState::ExitConfirmation,
                        selection_index: 0,
                        ..(*self).clone()
                    },

                    _ => (*self).clone(),
                }
            }

            /*
             * This is main logic to end the program
             * This is called the EXIT LOOP PROTOCOL
             */
            (ViewState::ExitConfirmation, Action::NavigateUp) => {
                let new_idx = upper_bound(current_idx, EXIT_MENU.len());
                AppState {
                    selection_index: new_idx,
                    ..(*self).clone()
                }
            }

            (ViewState::ExitConfirmation, Action::NavigateDown) => {
                let new_idx = lower_bound(current_idx, EXIT_MENU.len());
                AppState {
                    selection_index: new_idx,
                    ..(*self).clone()
                }
            }

            (ViewState::ExitConfirmation, Action::Select) => {
                let selected_item = EXIT_MENU[current_idx];

                match selected_item {
                    ExitOptions::Yes => AppState {
                        exit_requested: true,
                        ..(*self).clone()
                    },
                    ExitOptions::No => AppState {
                        active_view: ViewState::MainMenu,
                        selection_index: 0,
                        ..(*self).clone()
                    },
                }
            }

            (ViewState::ExitConfirmation, Action::Back) => AppState {
                active_view: ViewState::MainMenu,
                exit_requested: false,
                selection_index: 0,
            },
            _ => (*self).clone(),
        };

        next_state.into()
    }
}

fn upper_bound(current_idx: usize, menu_length: usize) -> usize {
    let new_idx = if current_idx > 0 {
        current_idx - 1
    } else {
        menu_length - 1
    };

    new_idx
}

fn lower_bound(current_idx: usize, menu_length: usize) -> usize {
    let new_idx = if current_idx < menu_length - 1 {
        current_idx + 1
    } else {
        0
    };
    new_idx
}
