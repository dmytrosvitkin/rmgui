use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};
use std::mem::replace as mem_replace;

use crate::Command;

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

pub struct WindowCommands{
    on_launch_command:Command,
    on_close_command:Command
}

impl WindowCommands{
    pub fn new<LC:FnMut()+Send+Sync+'static,CC:FnMut()+Send+Sync+'static>(on_launch_command:LC,on_close_command:CC)->Self{
        let on_launch_command:Command=Some(Box::new(on_launch_command));
        let on_close_command:Command=Some(Box::new(on_close_command));
        //
        Self{
            on_launch_command,
            on_close_command
        }
    }

    pub fn new_empty()->Self{
        Self::new(
            ||{},
            ||{}
        )
    }

    pub fn replace_on_launch<LC:FnMut()+Send+Sync+'static>(&mut self,command:LC)->Command{
        let command:Command=Some(Box::new(command));
        let on_launch_command:&mut Command=&mut self.on_launch_command;
        //
        if on_launch_command.is_some(){
            return mem_replace(on_launch_command,command)
        }
        None
    }

    pub fn replace_on_close<CC:FnMut()+Send+Sync+'static>(&mut self,command:CC)->Command{
        let command:Command=Some(Box::new(command));
        let on_close_command:&mut Command=&mut self.on_close_command;
        //
        if on_close_command.is_some(){
            return mem_replace(on_close_command,command)
        }
        None
    }

    fn inner_replace_on_launch(&mut self,command:Command)->Command{
        mem_replace(&mut self.on_launch_command,command)
    }

    fn inner_replace_on_close(&mut self,command:Command)->Command{
        mem_replace(&mut self.on_close_command,command)
    }

    fn run_on_launch(){}

    fn run_on_close(){}
}

impl Window{
    pub fn on_launch<LC:FnMut()+Send+Sync+'static>(&self,command:LC)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let new_command:Command=Some(Box::new(command));
        let previous_command:Command;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            let Some(window_data)=window_data_unit.as_window_data_mut()else{
                return Err(WindowError::DeletedWindow{window_id:window_index})
            };
            //
            let window_commands:&mut WindowCommands=window_data.as_window_commands_mut();
            previous_command=mem_replace(&mut window_commands.on_launch_command,new_command)
        }
        drop(previous_command);
        //
        Ok(self)
    }

    pub fn on_close<CC:FnMut()+Send+Sync+'static>(&self,command:CC)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let new_command:Command=Some(Box::new(command));
        let previous_command:Command;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            let Some(window_data)=window_data_unit.as_window_data_mut()else{
                return Err(WindowError::DeletedWindow{window_id:window_index})
            };
            //
            let window_commands:&mut WindowCommands=window_data.as_window_commands_mut();
            previous_command=mem_replace(&mut window_commands.on_close_command,new_command)
        }
        drop(previous_command);
        //
        Ok(self)
    }
}