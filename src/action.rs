#[derive(Clone, Copy, Debug)]
pub enum Action {
    NavigateUp,
    NavigateDown,
    Select,
    Back,
    SetHoverIndex(usize),
}
