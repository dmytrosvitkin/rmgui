use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{WindowSize,WindowPosition};
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone,Copy)]
pub struct WindowGeometry{
    window_size:WindowSize,
    window_position:WindowPosition
}

impl WindowGeometry{
    pub const fn new(window_size:WindowSize,window_position:WindowPosition)->Self{
        Self{
            window_size,
            window_position
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            WindowSize::new_default(),
            WindowPosition::new_default()
        )
    }

    pub const fn as_window_size(&self)->&WindowSize{
        &self.window_size
    }

    pub const fn as_window_position(&self)->&WindowPosition{
        &self.window_position
    }

    pub const fn as_window_size_mut(&mut self)->&mut WindowSize{
        &mut self.window_size
    }

    pub const fn as_window_position_mut(&mut self)->&mut WindowPosition{
        &mut self.window_position
    }

    pub const fn get_window_size(&self)->WindowSize{
        self.window_size
    }

    pub const fn get_window_position(&self)->WindowPosition{
        self.window_position
    }

    pub const fn set_window_size(&mut self,window_size:WindowSize)->&mut Self{
        self.window_size=window_size;
        self
    }

    pub const fn set_window_position(&mut self,window_position:WindowPosition)->&mut Self{
        self.window_position=window_position;
        self
    }
}

impl Window{
    pub fn get_window_geometry(&self)->WindowResult<WindowGeometry>{
        let window_index:usize=self.get_raw_window_id();
        let window_geometry:WindowGeometry;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_geometry=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().get_window_geometry(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_geometry)
    }

    pub fn set_window_geometry(&self,window_geometry:WindowGeometry)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().set_window_geometry(window_geometry);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}