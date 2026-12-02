pub(super)struct Visibility{
    is_transparent:bool,
    is_hidden:bool,
    is_on_screenshare:bool,
    is_on_tasklbar:bool
}

impl Visibility{
    pub(super)const fn default()->Self{
        Self{
            is_hidden:false,
            is_transparent:false,
            is_on_screenshare:true,
            is_on_tasklbar:true
        }
    }

    pub(super)const fn is_hidden(&self)->bool{
        self.is_hidden
    }

    pub(super)const fn is_transparent(&self)->bool{
        self.is_transparent
    }

    pub(super)const fn is_on_screenshare(&self)->bool{
        self.is_on_screenshare
    }

    pub(super)const fn is_on_taskbar(&self)->bool{
        self.is_on_tasklbar
    }

    pub(super)const fn change_is_hidden(&mut self,is_hidden:bool)->&mut Self{
        self.is_hidden=is_hidden;
        self
    }

    pub(super)const fn change_is_transparent(&mut self,is_transparent:bool)->&mut Self{
        self.is_transparent=is_transparent;
        self
    }

    pub(super)const fn change_is_on_screenshare(&mut self,is_on_screenshare:bool)->&mut Self{
        self.is_on_screenshare=is_on_screenshare;
        self
    }

    pub(super)const fn change_is_on_taskbar(&mut self,is_on_taskbar:bool)->&mut Self{
        self.is_on_tasklbar=is_on_taskbar;
        self
    }
}