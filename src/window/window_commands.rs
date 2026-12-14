use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

pub type WindowCommand=Box<dyn FnMut()+Send>;

pub struct WindowCommands{
    on_launch_command:WindowCommand,
    on_close_command:WindowCommand
}