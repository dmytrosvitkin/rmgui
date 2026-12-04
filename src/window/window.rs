use crate::window::TitlebarButtons;

use super::visibility::*;
use super::icon::*;
use super::size::*;
use super::position::*;
use super::decoration::*;

pub struct Window{
    window_id:u32
}

struct WindowData{
    is_running:bool,

    title:String,
    icons:Icons,

    sizes:WindowSize<u32>,
    is_resizable:Size<bool>,
    position:Position<i32>,

    decoration:Decoration,
    titlebar_buttons:TitlebarButtons,
    visibility:Visibility
}
