#[derive(Clone,Copy)]
pub(super)struct DecorationSetting{
    is_decorated:bool
}

impl DecorationSetting{
    pub(super)const fn new(is_decorated:bool)->Self{
        Self{
            is_decorated
        }
    }

    pub(super)const fn is_decorated(self)->bool{
        self.is_decorated
    }

    pub(super)const fn change_is_decorated(&mut self,is_decorated:bool)->&mut Self{
        self.is_decorated=is_decorated;
        self
    }
}