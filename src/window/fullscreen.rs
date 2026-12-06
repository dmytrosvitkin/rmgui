#[derive(Clone,Copy)]
pub(super)struct FullscreenSetting{
    is_maximized:bool,
    is_fullscreen_allowed:bool,// I.E., "can it be switched by a user".
    fullscreen_mode:FullscreenMode
}

#[derive(Clone,Copy)]
pub(super)enum FullscreenMode{
    None,
    Fullscreen,
    BorderlessWindowed,
}

impl FullscreenSetting{
    pub(super)const fn new(is_maximized:bool,is_fullscreen_allowed:bool,fullscreen_mode:FullscreenMode)->Self{
        Self{
            is_maximized,
            is_fullscreen_allowed,
            fullscreen_mode
        }
    }

    pub(super)const fn is_maximized(&self)->bool{
        self.is_maximized
    }

    pub(super)const fn is_fullscreen_allowed(&self)->bool{
        self.is_fullscreen_allowed
    }

    pub(super)const fn get_fullscreen_mode(&self)->FullscreenMode{
        self.fullscreen_mode
    }

    pub(super)const fn get_fullscreen_setting(&self)->(bool,bool,FullscreenMode){
        (
            self.is_maximized(),
            self.is_fullscreen_allowed(),
            self.get_fullscreen_mode()
        )
    }

    pub(super)const fn change_is_maximized(&mut self,is_maximized:bool)->&mut Self{
        self.is_maximized=is_maximized;
        self
    }

    pub(super)const fn change_is_fullscreen_allowed(&mut self,is_fullscreen_allowed:bool)->&mut Self{
        self.is_fullscreen_allowed=is_fullscreen_allowed;
        self
    }

    pub(super)const fn set_fullscreen_mode(&mut self,fullscreen_mode:FullscreenMode)->&mut Self{
        self.fullscreen_mode=fullscreen_mode;
        self
    }

    pub(super) const fn set_fullscreen_setting(&mut self,is_maximized:bool,is_fullscreen_allowed:bool,fullscreen_mode:FullscreenMode)->&mut Self{
        self
            .change_is_maximized(is_maximized)
            .change_is_fullscreen_allowed(is_fullscreen_allowed)
            .set_fullscreen_mode(fullscreen_mode)
    }
}