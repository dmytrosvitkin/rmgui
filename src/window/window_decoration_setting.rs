use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{WindowTitlebarButtons,WindowTheme};
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy)]
pub struct WindowDecorationSetting{
    is_decorated:bool,
    window_titlebar_buttons:WindowTitlebarButtons,
    window_theme:WindowTheme
}

impl WindowDecorationSetting{
    pub const fn new(is_decorated:bool,window_titlebar_buttons:WindowTitlebarButtons,window_theme:WindowTheme)->Self{
        Self{
            is_decorated,
            window_titlebar_buttons,
            window_theme
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            true,
            WindowTitlebarButtons::new_default(),
            WindowTheme::System
        )
    }

    pub const fn as_is_decorated(&self)->&bool{
        &self.is_decorated
    }

    pub const fn as_window_titlebar_buttons(&self)->&WindowTitlebarButtons{
        &self.window_titlebar_buttons
    }

    pub const fn as_window_theme(&self)->&WindowTheme{
        &self.window_theme
    }

    pub const fn as_is_decorated_mut(&mut self)->&mut bool{
        &mut self.is_decorated
    }

    pub const fn as_window_titlebar_buttons_mut(&mut self)->&mut WindowTitlebarButtons{
        &mut self.window_titlebar_buttons
    }

    pub const fn as_window_theme_mut(&mut self)->&mut WindowTheme{
        &mut self.window_theme
    }

    pub const fn is_decorated(&self)->bool{
        self.is_decorated
    }

    pub const fn get_window_titlebar_buttons(&self)->WindowTitlebarButtons{
        self.window_titlebar_buttons
    }

    pub const fn get_window_theme(&self)->WindowTheme{
        self.window_theme
    }

    pub const fn change_is_decorated(&mut self,is_decorated:bool)->&mut Self{
        self.is_decorated=is_decorated;
        self
    }

    pub const fn set_window_titlebar_buttons(&mut self,window_titlebar_buttons:WindowTitlebarButtons)->&mut Self{
        self.window_titlebar_buttons=window_titlebar_buttons;
        self
    }

    pub const fn set_window_theme(&mut self,window_theme:WindowTheme)->&mut Self{
        self.window_theme=window_theme;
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
}