use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy,Debug)]
pub enum WindowLevel{
    Top,
    Middle,
    Bottom
}

impl Window{
    pub fn get_window_level(&self)->WindowResult<WindowLevel>{
        let window_index:usize=self.get_raw_window_id();
        let window_geometry:WindowLevel;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_geometry=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().get_window_level(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_geometry)
    }

    pub fn set_window_level(&self,window_level:WindowLevel)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().set_window_level(window_level);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}