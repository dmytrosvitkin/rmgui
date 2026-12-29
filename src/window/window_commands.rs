use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};
use std::mem::replace as mem_replace;

use crate::{BoxedCommand, box_command, some_box_command};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

struct WindowCommand{
    command:Option<BoxedCommand>,
    is_running:bool
}

impl WindowCommand{
    fn new<C:FnMut()+Send+Sync+'static>(command:C)->Self{
        Self{
            command:some_box_command(command),
            is_running:false
        }
    }

    fn new_empty()->Self{
        Self::new(
            ||{}
        )
    }

    fn as_command(&self)->&Option<BoxedCommand>{
        &self.command
    }

    fn as_command_mut(&mut self)->&mut Option<BoxedCommand>{
        &mut self.command
    }

    fn is_some(&self)->bool{
        self.command.is_some()
    }

    fn is_none(&self)->bool{
        self.command.is_none()
    }

    fn is_running(&self)->bool{
        self.is_running
    }

    fn replace_command<C:FnMut()+Send+Sync+'static>(&mut self,command:C)->Option<BoxedCommand>{
        mem_replace(
            self.as_command_mut(),
            some_box_command(command)
        )
    }

    fn take_window_command(&mut self)->Option<BoxedCommand>{
        if!self.is_running(){
            self.is_running=true;
            //
            return self.command.take()
        }
        None
    }

    fn give_window_command(&mut self,command:Option<BoxedCommand>)->Option<BoxedCommand>{
        if self.is_running(){// In case command was finished beforehand, somehow.
            let command:BoxedCommand=command?;
            //
            self.is_running=false;
            //
            if self.command.is_none(){
                self.command=Some(command);
                return None
            }
            return Some(command)
        }
        None
    }
}

fn run_option_boxed_command(option_boxed_command:&mut Option<BoxedCommand>){
    if let Some(boxed_command)=option_boxed_command{
        boxed_command()
    }
}

pub struct WindowCommands{
    on_launch_command:WindowCommand,
    on_close_command:WindowCommand
}

impl WindowCommands{
    pub fn new<LC:FnMut()+Send+Sync+'static,CC:FnMut()+Send+Sync+'static>(on_launch_command:LC,on_close_command:CC)->Self{
        let on_launch_command:WindowCommand=WindowCommand::new(on_launch_command);
        let on_close_command:WindowCommand=WindowCommand::new(on_close_command);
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

    pub fn as_on_launch_command(&self)->&WindowCommand{
        &self.on_launch_command
    }

    pub fn as_on_close_command(&self)->&WindowCommand{
        &self.on_close_command
    }

    pub fn as_on_launch_command_mut(&mut self)->&mut WindowCommand{
        &mut self.on_launch_command
    }

    pub fn as_on_close_command_mut(&mut self)->&mut WindowCommand{
        &mut self.on_close_command
    }
}

impl Window{
    pub fn on_launch<LC:FnMut()+Send+Sync+'static>(&self,on_launch_command:LC)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let previous_on_launch_command:Option<BoxedCommand>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            previous_on_launch_command=match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().as_on_launch_command_mut().replace_command(on_launch_command),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        drop(previous_on_launch_command);
        //
        Ok(self)
    }

    pub fn on_close<CC:FnMut()+Send+Sync+'static>(&self,on_close_command:CC)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let previous_on_close_command:Option<BoxedCommand>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            previous_on_close_command=match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().as_on_close_command_mut().replace_command(on_close_command),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        drop(previous_on_close_command);
        //
        Ok(self)
    }
}