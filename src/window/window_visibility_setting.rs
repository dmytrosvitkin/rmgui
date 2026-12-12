use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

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
    pub fn get_window_visibility_setting(&self)->WindowResult<WindowVisibilitySetting>{
        let window_index:usize=self.get_raw_window_id();
        let window_visibility_setting:WindowVisibilitySetting;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_visibility_setting=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().get_window_visibility_setting(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_visibility_setting)
    }

    pub fn set_window_visibility_setting(&self,window_visibility_setting:WindowVisibilitySetting)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().set_window_visibility_setting(window_visibility_setting);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_hidden(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_hidden:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_hidden=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_visibility_setting().is_hidden(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_hidden)
    }

    pub fn change_is_hidden(&self,is_hidden:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_visibility_setting_mut().change_is_hidden(is_hidden);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_transparent(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_transparent:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_transparent=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_visibility_setting().is_transparent(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_transparent)
    }

    pub fn change_is_transparent(&self,is_transparent:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_visibility_setting_mut().change_is_transparent(is_transparent);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_on_screenshare(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_on_screenshare:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_on_screenshare=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_visibility_setting().is_on_screenshare(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_on_screenshare)
    }

    pub fn change_is_on_screenshare(&self,is_on_screenshare:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_visibility_setting_mut().change_is_on_screenshare(is_on_screenshare);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_on_taskbar(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_on_taskbar:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_on_taskbar=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_visibility_setting().is_on_taskbar(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_on_taskbar)
    }

    pub fn change_is_on_taskbar(&self,is_on_taskbar:bool)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_visibility_setting_mut().change_is_on_taskbar(is_on_taskbar);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}