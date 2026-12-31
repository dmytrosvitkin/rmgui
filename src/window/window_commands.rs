use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};
use std::mem::replace as mem_replace;

use crate::{BoxedCommand, box_command, some_box_command};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

struct WindowCommand{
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

    /*
    fn replace_boxed_command(&mut self,boxed_command:BoxedCommand)->Option<BoxedCommand>{
        self.replace_option_boxed_command(Some(boxed_command))
    }

    fn replace_command<C:FnMut()+Send+Sync+'static>(&mut self,command:C)->Option<BoxedCommand>{
        self.replace_boxed_command(box_command(command))
    }
    */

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
                return self.replace_option_boxed_command(option_boxed_command)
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
