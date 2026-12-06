use std::sync::RwLock;

use winit::window::Fullscreen;

use super::fullscreen::*;
use super::id::*;
use super::titlebar_buttons::*;
use super::visibility::*;
use super::icon::*;
use super::size::*;
use super::position::*;
use super::decoration::*;

static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());

#[derive(Clone,Copy)]
pub struct Window{
    window_id:Id<u32>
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
    visibility:Visibility,
    fullscreen:FullscreenSetting
}

struct WindowDataUnit{
    window_data_unit:Option<Box<WindowData>>
}

impl WindowData{
    const fn default()->Self{
        Self{is_running:false,title:String::from("New Application Window"),icons:None, sizes: (), is_resizable: (), position: (), decoration: (), titlebar_buttons: (), visibility: (), fullscreen: () }
    }
}