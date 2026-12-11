use crate::Window;

#[derive(Clone,Copy)]
pub struct WindowDecorationSetting{
    is_decorated:bool,
    window_titlebar_buttons:WindowTitlebarButtons
}

impl WindowDecorationSetting{
    pub const fn new(is_decorated:bool,window_titlebar_buttons:WindowTitlebarButtons)->Self{
        Self{
            is_decorated,
            window_titlebar_buttons
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            true,
            WindowTitlebarButtons::new_default()
        )
    }

    pub const fn as_is_decorated(&self)->&bool{
        &self.is_decorated
    }

    pub const fn as_window_titlebar_buttons(&self)->&WindowTitlebarButtons{
        &self.window_titlebar_buttons
    }

    pub const fn as_is_decorated_mut(&mut self)->&mut bool{
        &mut self.is_decorated
    }

    pub const fn as_window_titlebar_buttons_mut(&mut self)->&mut WindowTitlebarButtons{
        &mut self.window_titlebar_buttons
    }

    pub const fn is_decorated(&self)->bool{
        self.is_decorated
    }

    pub const fn get_window_titlebar_buttons(&self)->WindowTitlebarButtons{
        self.window_titlebar_buttons
    }

    pub const fn change_is_decorated(&mut self,is_decorated:bool)->&mut Self{
        self.is_decorated=is_decorated;
        self
    }

    pub const fn set_window_titlebar_buttons(&mut self,window_titlebar_buttons:WindowTitlebarButtons)->&mut Self{
        self.window_titlebar_buttons=window_titlebar_buttons;
        self
    }
}

#[derive(Clone,Copy)]
pub struct WindowTitlebarButtons{
    minimize_button:bool,
    maximize_button:bool,
    close_button:bool
}

impl WindowTitlebarButtons{
    pub const fn new(minimize_button:bool,maximize_button:bool,close_button:bool)->Self{
        Self{
            minimize_button,
            maximize_button,
            close_button
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            true,
            true,
            true
        )
    }

    pub const fn as_minimize_button(&self)->&bool{
        &self.minimize_button
    }

    pub const fn as_maximize_button(&self)->&bool{
        &self.maximize_button
    }

    pub const fn as_close_button(&self)->&bool{
        &self.close_button
    }

    pub const fn as_minimize_button_mut(&mut self)->&mut bool{
        &mut self.minimize_button
    }

    pub const fn as_maximize_button_mut(&mut self)->&mut bool{
        &mut self.maximize_button
    }

    pub const fn as_close_button_mut(&mut self)->&mut bool{
        &mut self.close_button
    }

    pub const fn get_minimize_button(&self)->bool{
        self.minimize_button
    }

    pub const fn get_maximize_button(&self)->bool{
        self.maximize_button
    }

    pub const fn get_close_button(&self)->bool{
        self.close_button
    }

    pub const fn set_minimize_button(&mut self,minimize_button:bool)->&mut Self{
        self.minimize_button=minimize_button;
        self
    }

    pub const fn set_maximize_button(&mut self,maximize_button:bool)->&mut Self{
        self.maximize_button=maximize_button;
        self
    }

    pub const fn set_close_button(&mut self,close_button:bool)->&mut Self{
        self.close_button=close_button;
        self
    }
}

impl Window{
    pub fn get_window_decoration_setting(){}

    pub fn set_window_decoration_setting(){}

    pub fn is_decorated(){}

    pub fn change_is_decorated(){}

    pub fn get_window_titlebar_buttons(){}

    pub fn set_window_titlebar_buttons(){}

    pub fn get_minimize_button(){}

    pub fn set_minimize_button(){}

    pub fn get_maximize_button(){}

    pub fn set_maximize_button(){}

    pub fn get_close_button(){}

    pub fn set_close_button(){}
}