pub(super)struct Visibility{
    is_transparent:bool,
    is_hidden:bool,
    is_on_screenshare:bool,
    is_on_tasklbar:bool
}

impl Visibility{
    pub(super)const fn is_transparent(&self)->bool{
        self.is_transparent
    }

    pub(super)const fn is_hidden(&self)->bool{
        self.is_hidden
    }

    pub(super)const fn is_on_screenshare(&self)->bool{
        self.is_on_screenshare
    }

    pub(super)const fn is_on_taskbar(&self)->bool{
        self.is_on_tasklbar
    }

}