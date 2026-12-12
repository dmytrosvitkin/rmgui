use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy)]
pub struct WindowFullscreenSetting{
    is_maximized:bool,
    is_fullscreen_allowed:bool,// I.E., "can it be switched by a user".
    window_fullscreen_mode:WindowFullscreenMode
}

#[derive(Clone,Copy)]
pub enum WindowFullscreenMode{
    None,
    Fullscreen,
    BorderlessWindowed,
}

impl WindowFullscreenSetting{
    pub const fn new(is_maximized:bool,is_fullscreen_allowed:bool,window_fullscreen_mode:WindowFullscreenMode)->Self{
        Self{
            is_maximized,
            is_fullscreen_allowed,
            window_fullscreen_mode
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            false,
            false,
            WindowFullscreenMode::None
        )
    }

    pub const fn as_is_maximized(&self)->&bool{
        &self.is_maximized
    }

    pub const fn as_is_fullscreen_allowed(&self)->&bool{
        &self.is_fullscreen_allowed
    }

    pub const fn as_window_fullscreen_mode(&self)->&WindowFullscreenMode{
        &self.window_fullscreen_mode
    }

    pub const fn as_is_maximized_mut(&mut self)->&mut bool{
        &mut self.is_maximized
    }

    pub const fn as_is_fullscreen_allowed_mut(&mut self)->&mut bool{
        &mut self.is_fullscreen_allowed
    }

    pub const fn as_window_fullscreen_mode_mut(&mut self)->&mut WindowFullscreenMode{
        &mut self.window_fullscreen_mode
    }

    pub const fn is_maximized(&self)->bool{
        self.is_maximized
    }

    pub const fn is_fullscreen_allowed(&self)->bool{
        self.is_fullscreen_allowed
    }

    pub const fn get_window_fullscreen_mode(&self)->WindowFullscreenMode{
        self.window_fullscreen_mode
    }

    pub const fn change_is_maximized(&mut self,is_maximized:bool)->&mut Self{
        self.is_maximized=is_maximized;
        self
    }

    pub const fn change_is_fullscreen_allowed(&mut self,is_fullscreen_allowed:bool)->&mut Self{
        self.is_fullscreen_allowed=is_fullscreen_allowed;
        self
    }

    pub const fn set_window_fullscreen_mode(&mut self,window_fullscreen_mode:WindowFullscreenMode)->&mut Self{
        self.window_fullscreen_mode=window_fullscreen_mode;
        self
    }
}

impl Window{
    pub fn get_window_fullscreen_setting(&self)->WindowResult<WindowFullscreenSetting>{
        let window_index:usize=self.get_raw_window_id();
        let window_fullscreen_setting:WindowFullscreenSetting;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_fullscreen_setting=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().get_window_fullscreen_setting(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_fullscreen_setting)
    }

    pub fn set_window_fullscreen_setting(&self,window_fullscreen_setting:WindowFullscreenSetting)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().set_window_fullscreen_setting(window_fullscreen_setting);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_maximized(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_maximized:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_maximized=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_fullscreen_setting().is_maximized(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_maximized)
    }

    pub fn change_is_maximized(&self,is_maximized:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_fullscreen_setting_mut().change_is_maximized(is_maximized);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_fullscreen_allowed(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_fullscreen_allowed:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_fullscreen_allowed=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_fullscreen_setting().is_fullscreen_allowed(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_fullscreen_allowed)
    }

    pub fn change_is_fullscreen_allowed(&self,is_fullscreen_allowed:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_fullscreen_setting_mut().change_is_fullscreen_allowed(is_fullscreen_allowed);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_window_fullscreen_mode(&self)->WindowResult<WindowFullscreenMode>{
        let window_index:usize=self.get_raw_window_id();
        let window_fullscreen_mode:WindowFullscreenMode;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_fullscreen_mode=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_fullscreen_setting().get_window_fullscreen_mode(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_fullscreen_mode)
    }

    pub fn set_window_fullscreen_mode(&self,window_fullscreen_mode:WindowFullscreenMode)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_fullscreen_setting_mut().set_window_fullscreen_mode(window_fullscreen_mode);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    } 
}