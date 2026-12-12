use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED},window_decoration_setting};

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
    pub fn get_window_decoration_setting(&self)->WindowResult<WindowDecorationSetting>{
        let window_index:usize=self.get_raw_window_id();
        let window_decoration_setting:WindowDecorationSetting;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_decoration_setting=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().get_window_decoration_setting(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_decoration_setting)
    }

    pub fn set_window_decoration_setting(&self,window_decoration_setting:WindowDecorationSetting)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().set_window_decoration_setting(window_decoration_setting);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_decorated(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_decorated:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_decorated=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_decoration_setting().is_decorated(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_decorated)
    }

    pub fn change_is_decorated(&self,is_decorated:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_decoration_setting_mut().change_is_decorated(is_decorated);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_window_titlebar_buttons(&self)->WindowResult<WindowTitlebarButtons>{
        let window_index:usize=self.get_raw_window_id();
        let window_titlebar_buttons:WindowTitlebarButtons;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_titlebar_buttons=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_decoration_setting().get_window_titlebar_buttons(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_titlebar_buttons)
    }

    pub fn set_window_titlebar_buttons(&self,window_titlebar_buttons:WindowTitlebarButtons)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_decoration_setting_mut().set_window_titlebar_buttons(window_titlebar_buttons);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_minimize_button(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let minimize_button:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            minimize_button=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_decoration_setting().as_window_titlebar_buttons().get_minimize_button(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(minimize_button)
    }

    pub fn set_minimize_button(&self,minimize_button:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_decoration_setting_mut().as_window_titlebar_buttons_mut().set_minimize_button(minimize_button);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_maximize_button(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let maximize_button:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            maximize_button=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_decoration_setting().as_window_titlebar_buttons().get_maximize_button(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(maximize_button)
    }

    pub fn set_maximize_button(&self,maximize_button:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_decoration_setting_mut().as_window_titlebar_buttons_mut().set_maximize_button(maximize_button);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_close_button(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let close_button:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            close_button=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_decoration_setting().as_window_titlebar_buttons().get_close_button(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(close_button)
    }

    pub fn set_close_button(&self,close_button:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_decoration_setting_mut().as_window_titlebar_buttons_mut().set_close_button(close_button);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}