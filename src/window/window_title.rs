use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::utils::Title;
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone)]
pub struct WindowTitle{
        title:Title
}

impl WindowTitle{
    pub const fn new(title:Title)->Self{
        Self{
            title
        }
    }

    pub const fn as_window_title(&self)->&Title{
        &self.title
    }

    pub const fn as_window_title_mut(&mut self)->&mut Title{
        &mut self.title
    }

    pub fn get_title(&self)->Title{
        self.title.clone()
    }

    pub fn set_title(&mut self,title:Title)->&mut Self{
        self.title=title;
        self
    }
}

impl Window{
    pub fn get_window_title(&self)->WindowResult<WindowTitle>{
        let window_index:usize=self.get_raw_window_id();
        let window_title:WindowTitle;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_title=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().get_window_title(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_title)
    }

    pub fn set_window_title(&self,window_title:WindowTitle)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().set_window_title(window_title);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_title(&self)->WindowResult<Title>{
        let window_index:usize=self.get_raw_window_id();
        let title:Title;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            title=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_title().get_title(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(title)
    }

    pub fn set_title(&self,title:Title)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_title_mut().set_title(title);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}