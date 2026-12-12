use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::utils::Size;
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy)]
pub struct WindowSize{
    size:Size<u32>,
    min_size:Size<u32>,
    max_size:Size<u32>,
    is_resizable:Size<bool>
}

impl WindowSize{
    pub const fn new(size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>,is_resizable:Size<bool>)->Self{
        if min_size.is_smaller_equal_than(max_size).are_all_true(){
            return Self{
                size:size
                    .min_bound(min_size)
                    .max_bound(max_size),
                min_size,
                max_size,
                is_resizable
            }
        }
        else{
            let min_size:Size<u32>=Size::new(
                0,
                0
            );
            let max_size:Size<u32>=Size::new(
                u32::MAX,
                u32::MAX
            );
            return Self{
                size:size
                    .min_bound(min_size)
                    .max_bound(max_size),
                min_size,
                max_size,
                is_resizable
            }
        }
    }

    pub const fn new_default()->Self{
        Self{
            size:Size::new(800,600),
            min_size:Size::new_min(),
            max_size:Size::new_max(),
            is_resizable:Size::new(true,true)
        }
    }

    pub const fn get_size(&self)->Size<u32>{
        self.size
    }

    pub const fn get_min_size(&self)->Size<u32>{
        self.min_size
    }

    pub const fn get_max_size(&self)->Size<u32>{
        self.max_size
    }

    pub const fn is_resizable(&self)->Size<bool>{
        self.is_resizable
    }

    pub const fn set_size(&mut self,size:Size<u32>)->&mut Self{
        let size:Size<u32>=size
            .min_bound(self.get_min_size())
            .max_bound(self.get_max_size());
        self.size=size;
        self
    }

    pub const fn set_min_size(&mut self,min_size:Size<u32>)->&mut Self{
        self.min_size=min_size;
        self.max_size.min_bound_mut(min_size);
        self.size.min_bound_mut(min_size);
        self
    }

    pub const fn set_max_size(&mut self,max_size:Size<u32>)->&mut Self{
        self.max_size=max_size;
        self.min_size.max_bound_mut(max_size);
        self.size.max_bound_mut(max_size);
        self
    }

    pub const fn change_is_resizable(&mut self,is_resizable:Size<bool>)->&mut Self{
        self.is_resizable=is_resizable;
        self
    }

    pub const fn set_all_sizes(&mut self,size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>)->&mut Self{
        if min_size.is_smaller_equal_than(max_size).are_all_true(){
            self.min_size=min_size;
            self.max_size=max_size;
            //
            self.size=size
                .min_bound(min_size)
                .max_bound(max_size);
        }
        else{
            self.size=size
                .min_bound(self.get_min_size())
                .max_bound(self.get_max_size())
        }
        self
    }

    pub const fn set_all(&mut self,size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>,is_resizable:Size<bool>)->&mut Self{
        self
            .set_all_sizes(
                size,
                min_size,
                max_size
            )
            .change_is_resizable(is_resizable)
    }
}

impl Window{
    pub fn get_window_size(&self)->WindowResult<WindowSize>{
        let window_index:usize=self.get_raw_window_id();
        let window_size:WindowSize;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().get_window_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_size)
    }

    pub fn set_window_size(&self,window_size:WindowSize)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().set_window_size(window_size);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_size(&self)->WindowResult<Size<u32>>{
        let window_index:usize=self.get_raw_window_id();
        let size:Size<u32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().as_window_size().get_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(size)
    }

    pub fn set_size(&self,size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().as_window_size_mut().set_size(size);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_min_size(&self)->WindowResult<Size<u32>>{
        let window_index:usize=self.get_raw_window_id();
        let min_size:Size<u32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            min_size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().as_window_size().get_min_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(min_size)
    }

    pub fn set_min_size(&self,min_size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().as_window_size_mut().set_min_size(min_size);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_max_size(&self)->WindowResult<Size<u32>>{
        let window_index:usize=self.get_raw_window_id();
        let max_size:Size<u32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            max_size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().as_window_size().get_max_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(max_size)
    }

    pub fn set_max_size(&self,max_size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().as_window_size_mut().set_max_size(max_size);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_resizable(&self)->WindowResult<Size<bool>>{
        let window_index:usize=self.get_raw_window_id();
        let is_resizable:Size<bool>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_resizable=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_geometry().as_window_size().is_resizable(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(is_resizable)
    }

    pub fn change_is_resizable(&self,is_resizable:Size<bool>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_geometry_mut().as_window_size_mut().change_is_resizable(is_resizable);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}