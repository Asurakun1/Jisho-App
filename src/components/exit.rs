use yew::prelude::*;

use crate::app::Selectable;
pub const EXIT_MENU: [ExitOptions; 2] = [ExitOptions::Yes, ExitOptions::No];

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ExitOptions {
    Yes,
    No,
}

impl ExitOptions {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Yes => "Yes - (Space/Enter)",
            Self::No => "No - (Back/Escape)",
        }
    }
}

impl Selectable for ExitOptions {
    fn all_options() -> &'static [Self]
    where
        Self: Sized,
    {
        &EXIT_MENU
    }
}

#[derive(Debug, PartialEq, Properties)]
pub struct ExitProps {
    pub selector: ExitOptions,
    pub on_select: Callback<ExitOptions>,
}

#[component]
pub fn Exit(props: &ExitProps) -> Html {
    html!(
        <div class="flex-1 flex flex-col items-center justify-center bg-black noselect">
            // Dialog Box
            <div class="border-2 border-green-500 p-10 bg-black shadow-[0_0_20px_rgba(34,197,94,0.2)] max-w-lg w-full mx-4">

                // Header/Question
                <div class="text-center mb-8">
                    <p class="text-3xl font-bold uppercase tracking-[0.2em] animate-pulse">
                        {"[ System Alert ]"}
                    </p>
                    <p class="text-xl mt-4 text-green-400">
                        {"Are you sure you want to terminate the session?"}
                    </p>
                </div>

                // Decision Menu
                <div class="flex flex-col gap-4">
                {
                    EXIT_MENU.iter().map(|&item|{
                        let is_selected = item == props.selector;

                        let on_click = {
                            let on_select = props.on_select.clone();
                            Callback::from(move |_| on_select.emit(item))
                        };

                        let (selection_styles, prefix) = if is_selected {
                            ("bg-green-500 text-black font-black shadow-[0_0_10px_rgba(34,197,94,0.5)]", "> ")
                        } else {
                            ("text-green-500 hover:bg-green-900/30", "  ")
                        };

                        html!(
                            <div
                                class={classes!(
                                    "cursor-pointer",
                                    "noselect",
                                    "text-xl",
                                    "p-3",
                                    "border",
                                    "border-green-500/30",
                                    "transition-all",
                                    "duration-150",
                                    selection_styles
                                )}
                                onclick={on_click}
                            >
                                {format!("{}{}", prefix, item.label())}
                            </div>
                        )
                    }).collect::<Html>()
                }
                </div>

                // Footer Hint
                <p class="text-xs text-green-800 mt-6 text-center uppercase tracking-tighter">
                    {"// select action to continue"}
                </p>
            </div>
        </div>
    )
}
