use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

pub type WindowCommand=Box<dyn FnMut()+Send+Sync>;

pub struct WindowCommands{
    on_launch_command:WindowCommand,
    on_close_command:WindowCommand
}

impl WindowCommands{
    pub fn new(on_launch_command:WindowCommand,on_close_command:WindowCommand)->Self{
        Self{
            on_launch_command,
            on_close_command
        }
    }

    pub fn new_default()->Self{
        Self::new(
            Box::new(||{}),
            Box::new(||{})
        )
    }
}

impl Window{
    pub fn on_close(&self,command:WindowCommand)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().on_close_command=command,
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn on_launch(&self,command:WindowCommand)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().on_launch_command=command,
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}