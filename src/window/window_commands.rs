use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};
use std::mem::replace as mem_replace;

use crate::{BoxedCommand, box_command, some_box_command};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

pub struct WindowCommand{
    option_boxed_command:Option<BoxedCommand>,
    is_running:bool
}

impl WindowCommand{
    fn new(option_boxed_command:Option<BoxedCommand>)->Self{
        Self{
            option_boxed_command:option_boxed_command,
            is_running:false
        }
    }

    fn new_empty()->Self{// Will be removed soon.
        Self::new(
            some_box_command(||{})
        )
    }

    fn as_option_boxed_command(&self)->&Option<BoxedCommand>{
        &self.option_boxed_command
    }

    fn as_option_boxed_command_mut(&mut self)->&mut Option<BoxedCommand>{
        &mut self.option_boxed_command
    }

    fn is_some(&self)->bool{
        self.option_boxed_command.is_some()
    }

    fn is_none(&self)->bool{
        self.option_boxed_command.is_none()
    }

    fn is_running(&self)->bool{
        self.is_running
    }

    fn replace_option_boxed_command(&mut self,option_boxed_command:Option<BoxedCommand>)->Option<BoxedCommand>{
        mem_replace(
            self.as_option_boxed_command_mut(),
            option_boxed_command
        )
    }

    fn take_option_boxed_command(&mut self)->Option<BoxedCommand>{
        if!self.is_running(){
            let command:BoxedCommand=self.option_boxed_command.take()?;
            //
            self.is_running=true;
            //
            return Some(command)
        }
        None
    }

    fn give_option_boxed_command(&mut self,option_boxed_command:Option<BoxedCommand>)->Option<BoxedCommand>{
        if self.is_running(){
            self.is_running=false;
            //
            if self.is_none()&&option_boxed_command.is_some(){
                self.option_boxed_command=option_boxed_command;
                return None
            }
        }
        option_boxed_command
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
        let on_launch_command:WindowCommand=WindowCommand::new(some_box_command(on_launch_command));
        let on_close_command:WindowCommand=WindowCommand::new(some_box_command(on_close_command));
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
    pub fn on_launch<LC:FnMut()+Send+Sync+'static>(&self,command:LC)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let option_boxed_command:Option<BoxedCommand>=some_box_command(command);
        let previous_option_boxed_command:Option<BoxedCommand>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            previous_option_boxed_command=match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_commands_mut().as_on_launch_command_mut().replace_option_boxed_command(option_boxed_command)},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        drop(previous_option_boxed_command);
        //
        Ok(self)
    }

    pub fn on_close<LC:FnMut()+Send+Sync+'static>(&self,command:LC)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let option_boxed_command:Option<BoxedCommand>=some_box_command(command);
        let previous_option_boxed_command:Option<BoxedCommand>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            previous_option_boxed_command=match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().as_on_close_command_mut().replace_option_boxed_command(option_boxed_command),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        drop(previous_option_boxed_command);
        //
        Ok(self)
    }

    pub(super)fn launch(&self)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let mut option_boxed_command:Option<BoxedCommand>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            option_boxed_command=match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().as_on_launch_command_mut().take_option_boxed_command(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        run_option_boxed_command(&mut option_boxed_command);
        //
        let secondary_option_boxed_command:Option<BoxedCommand>;
        let secondary_window_result:WindowResult<()>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            match window_registry_write_guard.get_mut(window_index){
                Some(window_data_unit)=>{
                    match window_data_unit.as_window_data_mut(){
                        Some(window_data)=>{
                            secondary_option_boxed_command=window_data.as_window_commands_mut().as_on_launch_command_mut().give_option_boxed_command(option_boxed_command);
                            secondary_window_result=Ok(())
                        },
                        None=>{
                            secondary_option_boxed_command=option_boxed_command;
                            secondary_window_result=Err(WindowError::DeletedWindow{window_id:window_index})
                        }
                    }
                },
                None=>{
                    secondary_option_boxed_command=option_boxed_command;
                    secondary_window_result=Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
                }
            }
        }
        drop(secondary_option_boxed_command);
        //
        match secondary_window_result{
            Ok(())=>Ok(self),
            Err(window_error)=>Err(window_error)
        }
    }

    pub(super)fn close(&self)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        //
        let mut option_boxed_command:Option<BoxedCommand>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            option_boxed_command=match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.as_window_commands_mut().as_on_close_command_mut().take_option_boxed_command(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        run_option_boxed_command(&mut option_boxed_command);
        //
        let secondary_option_boxed_command:Option<BoxedCommand>;
        let secondary_window_result:WindowResult<()>;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            match window_registry_write_guard.get_mut(window_index){
                Some(window_data_unit)=>{
                    match window_data_unit.as_window_data_mut(){
                        Some(window_data)=>{
                            secondary_option_boxed_command=window_data.as_window_commands_mut().as_on_close_command_mut().give_option_boxed_command(option_boxed_command);
                            secondary_window_result=Ok(())
                        },
                        None=>{
                            secondary_option_boxed_command=option_boxed_command;
                            secondary_window_result=Err(WindowError::DeletedWindow{window_id:window_index})
                        }
                    }
                },
                None=>{
                    secondary_option_boxed_command=option_boxed_command;
                    secondary_window_result=Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
                }
            }
        }
        drop(secondary_option_boxed_command);
        //
        match secondary_window_result{
            Ok(())=>Ok(self),
            Err(window_error)=>Err(window_error)
        }
    }
}