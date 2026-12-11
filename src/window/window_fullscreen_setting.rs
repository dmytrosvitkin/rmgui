use crate::Window;

#[derive(Clone,Copy)]
pub struct WindowFullscreenSetting{
    is_maximized:bool,
    is_fullscreen_allowed:bool,// I.E., "can it be switched by a user".
    window_fullscreen_mode:WindowFullscreenMode
}

#[derive(Clone,Copy)]
pub enum WindowFullscreenMode{
    None,
    Fullscreen,
    BorderlessWindowed,
}

impl WindowFullscreenSetting{
    pub const fn new(is_maximized:bool,is_fullscreen_allowed:bool,window_fullscreen_mode:WindowFullscreenMode)->Self{
        Self{
            is_maximized,
            is_fullscreen_allowed,
            window_fullscreen_mode
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            false,
            false,
            WindowFullscreenMode::None
        )
    }

    pub const fn as_is_maximized(&self)->&bool{
        &self.is_maximized
    }

    pub const fn as_is_fullscreen_allowed(&self)->&bool{
        &self.is_fullscreen_allowed
    }

    pub const fn as_window_fullscreen_mode(&self)->&WindowFullscreenMode{
        &self.window_fullscreen_mode
    }

    pub const fn as_is_maximized_mut(&mut self)->&mut bool{
        &mut self.is_maximized
    }

    pub const fn as_is_fullscreen_allowed_mut(&mut self)->&mut bool{
        &mut self.is_fullscreen_allowed
    }

    pub const fn as_window_fullscreen_mode_mut(&mut self)->&mut WindowFullscreenMode{
        &mut self.window_fullscreen_mode
    }

    pub const fn is_maximized(&self)->bool{
        self.is_maximized
    }

    pub const fn is_fullscreen_allowed(&self)->bool{
        self.is_fullscreen_allowed
    }

    pub const fn get_window_fullscreen_mode(&self)->WindowFullscreenMode{
        self.window_fullscreen_mode
    }

    pub const fn change_is_maximized(&mut self,is_maximized:bool)->&mut Self{
        self.is_maximized=is_maximized;
        self
    }

    pub const fn change_is_fullscreen_allowed(&mut self,is_fullscreen_allowed:bool)->&mut Self{
        self.is_fullscreen_allowed=is_fullscreen_allowed;
        self
    }

    pub const fn set_window_fullscreen_mode(&mut self,window_fullscreen_mode:WindowFullscreenMode)->&mut Self{
        self.window_fullscreen_mode=window_fullscreen_mode;
        self
    }
}

impl Window{
    pub fn get_window_fullscreen_setting(){}

    pub fn set_window_fullscreen_setting(){}

    pub fn is_maximized(){}

    pub fn change_is_maximized(){}

    pub fn is_fullscreen_allowed(){}

    pub fn change_is_fullscreen_allowed(){}

    pub fn get_window_fullscreen_mode(){}

    pub fn set_window_fullscreen_mode(){} 
}