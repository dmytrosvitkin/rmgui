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

#[derive(Clone,Copy)]
pub struct Window{
    window_id:Id<u32>
}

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

impl WindowData{
    fn new(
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
    )
    ->Self
    {
        Self{
            is_running,

            title,
            icons,

            size,
            is_resizable,
            position,

            decoration,
            titlebar_buttons,
            visibility,
            fullscreen
        }
    }

    const fn is_running(&self)->bool{
        self.is_running
    }

    const fn change_is_running(&mut self,is_running:bool)->&mut Self{
        self.is_running=is_running;
        self
    }

    const fn get_title_as_ref(&self)->&Title{
        &self.title
    }

    fn get_title(&self)->Title{
        self.title.clone()
    }

    fn set_title(&mut self,title:Title)->&mut Self{
        self.title=title;
        self
    }

    const fn get_icons_as_ref(&self)->&WindowIcons{
        &self.icons
    }

    fn get_icons(&self)->WindowIcons{
        self.icons.clone()
    }

    fn set_icons(&mut self,icons:WindowIcons)->&mut Self{
        self.icons=icons;
        self
    }
}

impl Default for WindowData{
    fn default()->Self{
        Self::new(
            false,

            Title::from_str(
                "New Application Window"
            ),
            WindowIcons::new(
                None,
                None
            ),

            WindowSize::new(
                Size::new(800,600),
                Size::new(0,0),
                Size::new(u32::MAX,u32::MAX)
            ),
            Size::new(
                true,
                true
            ),
            Position::new(
                0,
                0
            ),

            DecorationSetting::new(true),
            TitlebarButtons::new(
                true,
                true,
                true
            ),
            VisibilitySetting::new(
                false,
                false,
                true,
                true
            ),
            FullscreenSetting::new(
                false,
                false,
                FullscreenMode::None
            )
        )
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