#[derive(Clone,Copy)]
pub struct WindowFullscreenSetting{
    is_maximized:bool,
    is_fullscreen_allowed:bool,// I.E., "can it be switched by a user".
    fullscreen_mode:WindowFullscreenMode
}

#[derive(Clone,Copy)]
pub enum WindowFullscreenMode{
    None,
    Fullscreen,
    BorderlessWindowed,
}

impl WindowFullscreenSetting{
    pub const fn new(is_maximized:bool,is_fullscreen_allowed:bool,fullscreen_mode:WindowFullscreenMode)->Self{
        Self{
            is_maximized,
            is_fullscreen_allowed,
            fullscreen_mode
        }
    }

    pub const fn is_maximized(&self)->bool{
        self.is_maximized
    }

    pub const fn is_fullscreen_allowed(&self)->bool{
        self.is_fullscreen_allowed
    }

    pub const fn get_fullscreen_mode(&self)->WindowFullscreenMode{
        self.fullscreen_mode
    }

    pub const fn get_fullscreen_setting(&self)->(bool,bool,WindowFullscreenMode){
        (
            self.is_maximized(),
            self.is_fullscreen_allowed(),
            self.get_fullscreen_mode()
        )
    }

    pub const fn change_is_maximized(&mut self,is_maximized:bool)->&mut Self{
        self.is_maximized=is_maximized;
        self
    }

    pub const fn change_is_fullscreen_allowed(&mut self,is_fullscreen_allowed:bool)->&mut Self{
        self.is_fullscreen_allowed=is_fullscreen_allowed;
        self
    }

    pub const fn set_fullscreen_mode(&mut self,fullscreen_mode:WindowFullscreenMode)->&mut Self{
        self.fullscreen_mode=fullscreen_mode;
        self
    }

    pub  const fn set_fullscreen_setting(&mut self,is_maximized:bool,is_fullscreen_allowed:bool,fullscreen_mode:WindowFullscreenMode)->&mut Self{
        self
            .change_is_maximized(is_maximized)
            .change_is_fullscreen_allowed(is_fullscreen_allowed)
            .set_fullscreen_mode(fullscreen_mode)
    }
}