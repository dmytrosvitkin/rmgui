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