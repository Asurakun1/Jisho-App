use yew::prelude::*;

use crate::app::Selectable;

pub const MENU: [Menu; 4] = [Menu::Entry, Menu::Modify, Menu::Search, Menu::Exit];

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Menu {
    Entry,
    Modify,
    Search,
    Exit,
}

impl Menu {
    pub fn label(&self) -> &'static str {
        match self {
            Menu::Entry => "1. Entry（追加）",
            Menu::Modify => "2. Modify（編集）",
            Menu::Search => "3. Search（検索）",
            Menu::Exit => "4. Exit（終了）",
        }
    }
}

impl Selectable for Menu {
    fn all_options() -> &'static [Self]
    where
        Self: Sized,
    {
        &MENU
    }
}

#[derive(Debug, Properties, PartialEq)]
pub struct MainWindowProps {
    pub selector: Menu,
    pub on_select: Callback<Menu>,
}

#[component]
pub fn MainWindow(props: &MainWindowProps) -> Html {
    html!(
        <div class="w-[33%] border-2 outline-none">
            <div class="flex flex-col h-[20%] text-2xl font-bold p-[2%] border-b-2 justify-between">
            {"日本語ターミナル辞書v0.1.0"}
            <div class="noselect">{"メインメニュー"}</div>
            </div>
                <ul class="flex flex-col text-xl tracking-tight h-[80%] p-[2%]">
                {
                    MENU.iter().enumerate().map(|(_index, &item)|{

                        let is_selected = item == props.selector;

                        let on_click = {
                            let on_select = props.on_select.clone();
                            Callback::from(move |_| on_select.emit(item))
                        };
                        let selection_classes = if is_selected{
                            "bg-green-500 text-black font-bold"
                        }else{
                            "text-green-500 hover:bg-green-900"
                        };
                        html!{
                        <div class="pb-[2%] h-[13%]" onclick={on_click}>
                            <li class={classes!("flex", "border-2", "border-green-500", "pl-[2%]", "items-center", "h-full", "noselect", "cursor-pointer", selection_classes)}>{item.label()}</li>
                        </div>
                        }
                    }).collect::<Html>()

                }
                </ul>
        </div>
    )
}
