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

#[derive(Clone,Copy)]
pub(super)struct TitlebarButtons{
    minimize_button:bool,
    maximize_button:bool,
    close_button:bool,
}

impl TitlebarButtons{
    pub(super)const fn new(minimize_button_state:bool,maximize_button_state:bool,close_button_state:bool)->Self{
        Self{
            minimize_button:minimize_button_state,
            maximize_button:maximize_button_state,
            close_button:close_button_state,
        }
    }

    pub(super)const fn get_minimize_button_state(&self)->bool{
        self.minimize_button
    }

    pub(super)const fn get_maximize_button_state(&self)->bool{
        self.maximize_button
    }

    pub(super)const fn get_close_button_state(&self)->bool{
        self.close_button
    }

    pub(super)const fn get_all_buttons_states(&self)->[bool;3]{
        [
            self.get_minimize_button_state(),
            self.get_maximize_button_state(),
            self.get_close_button_state()
        ]
    }

    pub(super)const fn set_minimize_button_state(&mut self,minimize_button_state:bool)->&mut Self{
        self.close_button=minimize_button_state;
        self
    }

    pub(super)const fn set_maximize_button_state(&mut self,maximize_button_state:bool)->&mut Self{
        self.close_button=maximize_button_state;
        self
    }

    pub(super)const fn set_close_button_state(&mut self,close_button_state:bool)->&mut Self{
        self.close_button=close_button_state;
        self
    }

    pub(super)const fn set_all_buttons_states(&mut self,minimize_button_state:bool,maximize_button_state:bool,close_button_state:bool)->&mut Self{
        self
            .set_minimize_button_state(minimize_button_state)
            .set_maximize_button_state(maximize_button_state)
            .set_close_button_state(close_button_state)
    }
}