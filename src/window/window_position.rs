use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::utils::Position;
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy)]
pub struct WindowPosition{
    position:Position<i32>
}

impl WindowPosition{
    pub const fn new(position:Position<i32>)->Self{
        Self{
            position
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            Position::new(
                0,
                0
            )
        )
    }

    pub const fn as_position(&self)->&Position<i32>{
        &self.position
    }

    pub const fn as_position_mut(&mut self)->&mut Position<i32>{
        &mut self.position
    }

    pub const fn get_position(&self)->Position<i32>{
        self.position
    }

    pub const fn set_position(&mut self,position:Position<i32>)->&mut Self{
        self.position=position;
        self
    }
}

impl Window{
    pub fn get_window_position(&self)->WindowResult<WindowPosition>{
        let window_index:usize=self.get_raw_window_id();
        let window_position:WindowPosition;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_position=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().get_window_position(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_position)
    }

    pub fn set_window_position(&self,window_position:WindowPosition)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().set_window_position(window_position);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_position(&self)->WindowResult<Position<i32>>{
        let window_index:usize=self.get_raw_window_id();
        let position:Position<i32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            position=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().as_window_position().get_position(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(position)
    }

    pub fn set_position(&self,position:Position<i32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().as_window_position_mut().set_position(position);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}