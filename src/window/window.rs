use std::sync::RwLock;

use super::title::*;
use super::fullscreen::*;
use super::id::*;
use super::titlebar_buttons::*;
use super::visibility::*;
use super::icon::*;
use super::size::*;
use super::position::*;
use super::decoration::*;

static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());

#[derive(Clone)]
struct WindowData{
    is_running:bool,

    title:Title,
    icons:WindowIcons,

    size:WindowSize<u32>,
    is_resizable:Size<bool>,
    position:Position<i32>,

    decoration:DecorationSetting,
    titlebar_buttons:TitlebarButtons,
    visibility:VisibilitySetting,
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

            size:WindowSize::new(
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

            decoration:DecorationSetting::new(
                true
            ),
            titlebar_buttons:TitlebarButtons::new(
                true,
                true,
                true
            ),
            visibility:VisibilitySetting::new(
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

#[derive(Clone)]
struct WindowDataUnit{
    window_data_unit:Option<Box<WindowData>>
}

impl WindowDataUnit{
    const fn new(window_data_unit:Option<Box<WindowData>>)->Self{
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

    fn as_window_data_mut(&mut self)->Option<&mut WindowData>{
        self.window_data_unit.as_deref_mut()
    }

    fn get_window_data_unit(&self)->Option<Box<WindowData>>{
        self.window_data_unit.clone()
    }

    const fn take_window_data_unit(&mut self)->Option<Box<WindowData>>{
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

    fn set_window_data_unit(&mut self,window_data_unit:Option<Box<WindowData>>)->&mut Self{
        self.window_data_unit=window_data_unit;
        self
    }
}

#[derive(Clone,Copy)]
pub struct Window{
    window_id:Id<u32>
}

impl Window{
    pub fn dafault()->Self{
        let window_data:WindowData=WindowData::default();
        let window_data_unit:WindowDataUnit=WindowDataUnit::from_window_data(window_data);

        let window_registry_len:u32=WINDOW_REGISTRY.read().iter().len()as u32;

        /// HERE        

        Self{
            window_id:Id::new(window_registry_len-1)
        }
    }
}