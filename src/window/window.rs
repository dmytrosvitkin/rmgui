use std::sync::RwLock;

use super::title::*;
use super::fullscreen::*;
use super::id::*;
use super::titlebar_buttons::*;
use super::visibility::*;
use super::icon::*;
use super::size::*;
use super::position::*;
use super::decorations::*;

static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());

#[derive(Clone,Copy)]
pub struct Window{
    window_id:Id<u32>
}

struct WindowData{
    is_running:bool,

    title:Title,
    icons:WindowIcons,

    sizes:WindowSize<u32>,
    is_resizable:Size<bool>,
    position:Position<i32>,

    decorations:Decorations,
    titlebar_buttons:TitlebarButtons,
    visibility:Visibility,
    fullscreen:FullscreenSetting
}

impl Default for WindowData{
    fn default()->Self{
        Self{
            is_running:false,

            title:Title::from_str(
                "New Application Window"
            ),
            icons:WindowIcons::new(
                None,
                None
            ),

            sizes:WindowSize::new(
                Size::new(800,600),
                Size::new(0,0),
                Size::new(u32::MAX,u32::MAX)
            ),
            is_resizable:Size::new(
                true,
                true
            ),
            position:Position::new(
                0,
                0
            ),

            decorations:Decorations::new(true),
            titlebar_buttons:TitlebarButtons::new(
                true,
                true,
                true
            ),
            visibility:Visibility::new(
                false,
                false,
                true,
                true
            ),
            fullscreen:FullscreenSetting::new(
                false,
                false,
                FullscreenMode::None
            )
        }
    }
}

struct WindowDataUnit{
    window_data_unit:Option<Box<WindowData>>
}

impl WindowDataUnit{
    fn new(window_data_unit:Option<Box<WindowData>>)->Self{
        Self{
            window_data_unit
        }
    }

    fn from_window_data(window_data:WindowData)->Self{
        Self{
            window_data_unit:Some(Box::new(window_data))
        }
    }

    const fn none()->Self{
        Self{
            window_data_unit:None
        }
    }

    const fn as_window_data(&self)->Option<&WindowData>{
        match &self.window_data_unit{
            Some(boxed_window_data)=>Some(boxed_window_data),
            None=>None
        }
    }

    fn get_window_data_unit(&mut self)->Option<Box<WindowData>>{
        self.window_data_unit.take()
    }

    const fn is_none(&self)->bool{
        self.window_data_unit.is_none()
    }

    const fn is_some(&self)->bool{
        self.window_data_unit.is_some()
    }

    fn delete(&mut self)->&mut Self{
        self.window_data_unit=None;
        self
    }
}