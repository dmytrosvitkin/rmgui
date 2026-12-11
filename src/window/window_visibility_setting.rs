use crate::Window;

#[derive(Clone,Copy)]
pub struct WindowVisibilitySetting{
    is_hidden:bool,
    is_transparent:bool,
    is_on_screenshare:bool,
    is_on_taskbar:bool
}

impl WindowVisibilitySetting{
    pub const fn new(is_hidden:bool,is_transparent:bool,is_on_screenshare:bool,is_on_taskbar:bool)->Self{
        Self{
            is_hidden,
            is_transparent,
            is_on_screenshare,
            is_on_taskbar
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            false,
            false,
            true,
            true
        )
    }

    pub const fn as_is_hidden(&self)->&bool{
        &self.is_hidden
    }

    pub const fn as_is_transparent(&self)->&bool{
        &self.is_transparent
    }

    pub const fn as_is_on_screenshare(&self)->&bool{
        &self.is_on_screenshare
    }

    pub const fn as_is_on_taskbar(&self)->&bool{
        &self.is_on_taskbar
    }

    pub const fn as_is_hidden_mut(&mut self)->&mut bool{
        &mut self.is_hidden
    }

    pub const fn as_is_transparent_mut(&mut self)->&mut bool{
        &mut self.is_transparent
    }

    pub const fn as_is_on_screenshare_mut(&mut self)->&mut bool{
        &mut self.is_on_screenshare
    }

    pub const fn as_is_on_taskbar_mut(&mut self)->&mut bool{
        &mut self.is_on_taskbar
    }

    pub const fn is_hidden(&self)->bool{
        self.is_hidden
    }

    pub const fn is_transparent(&self)->bool{
        self.is_transparent
    }

    pub const fn is_on_screenshare(&self)->bool{
        self.is_on_screenshare
    }

    pub const fn is_on_taskbar(&self)->bool{
        self.is_on_taskbar
    }

    pub const fn change_is_hidden(&mut self,is_hidden:bool)->&mut Self{
        self.is_hidden=is_hidden;
        self
    }

    pub const fn change_is_transparent(&mut self,is_transparent:bool)->&mut Self{
        self.is_transparent=is_transparent;
        self
    }

    pub const fn change_is_on_screenshare(&mut self,is_on_screenshare:bool)->&mut Self{
        self.is_on_screenshare=is_on_screenshare;
        self
    }

    pub const fn change_is_on_taskbar(&mut self,is_on_taskbar:bool)->&mut Self{
        self.is_on_taskbar=is_on_taskbar;
        self
    }
}

impl Window{
    pub fn get_window_visibility_setting(){}

    pub fn set_window_visibility_setting(){}

    pub fn is_hidden(){}

    pub fn is_transparent(){}

    pub fn is_on_screenshare(){}

    pub fn is_on_taskbar(){}
}