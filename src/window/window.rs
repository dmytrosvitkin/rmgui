use std::sync::RwLock;

use winit::window::Fullscreen;

use crate::window::FullscreenSetting;
use crate::window::Id;
use crate::window::TitlebarButtons;

use super::visibility::*;
use super::icon::*;
use super::size::*;
use super::position::*;
use super::decoration::*;

static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());
static OBSOLETE_DISTS:RwLock<Vec<Id<u32>>>=RwLock::new(Vec::new());

pub struct Window{
    window_id:Id<u32>,// IDs are reusable, that way WINDOW_REGISTRY takes less space. IDs are determined by the `WindowDataUnit`'s index in `WINDOW_REGISTRY`.
    window_dist_id:Id<u32>// "Distinctifiers" are not reusable, that way a new window with reused ID has a different "distinctifier".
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
    window_data_unit:Box<Option<WindowData>>
}

