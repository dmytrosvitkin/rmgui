use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy)]
pub enum WindowTheme{
    Light,
    Dark,
    System
}

impl Window{
    pub fn get_window_theme(&self)->WindowResult<WindowTheme>{
        let window_index:usize=self.get_raw_window_id();
        let window_theme:WindowTheme;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_theme=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_decoration_setting().get_window_theme(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_theme)
    }

    pub fn set_window_theme(&self,window_theme:WindowTheme)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_decoration_setting_mut().set_window_theme(window_theme);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}