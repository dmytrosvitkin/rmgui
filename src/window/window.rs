use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::{WindowCommands,WindowConfig,window::WindowId,window_config};

pub(super)static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());
pub(super)const WR_POISONED:&str="[!] WINDOW_REGISTRY POISONED";

pub(super)struct WindowData{
    pub(super)is_running:bool,
    pub(super)window_config:WindowConfig,
    pub(super)window_commands:WindowCommands
}

impl WindowData{
    pub(super)const fn new(is_running:bool,window_config:WindowConfig,window_commands:WindowCommands)->Self{
        Self{
            is_running,
            window_config,
            window_commands
        }
    }

    pub(super)fn new_default()->Self{
        Self{
            is_running:false,
            window_config:WindowConfig::new_default(),
            window_commands:WindowCommands::new_empty()
        }
    }

    pub(super)const fn as_is_running(&self)->&bool{
        &self.is_running
    }

    pub(super)const fn as_window_config(&self)->&WindowConfig{
        &self.window_config
    }

    pub(super)const fn as_window_commands(&self)->&WindowCommands{
        &self.window_commands
    }

    pub(super)const fn as_is_running_mut(&mut self)->&mut bool{
        &mut self.is_running
    }

    pub(super)const fn as_window_config_mut(&mut self)->&mut WindowConfig{
        &mut self.window_config
    }

    pub(super)const fn as_window_commands_mut(&mut self)->&mut WindowCommands{
        &mut self.window_commands
    }

    pub(super)const fn is_running(&self)->bool{
        self.is_running
    }

    pub(super)fn get_window_config(&self)->WindowConfig{
        self.window_config.clone()
    }

    pub(super)const fn change_is_running(&mut self,is_running:bool)->&mut Self{
        self.is_running=is_running;
        self
    }

    pub(super)fn set_window_config(&mut self,window_config:WindowConfig)->&mut Self{
        self.window_config=window_config;
        self
    }
}

pub(super)struct WindowDataUnit{
    window_data_unit:Option<Box<WindowData>>
}

impl WindowDataUnit{
    pub(super)const fn new(window_data_unit:Option<Box<WindowData>>)->Self{
        Self{
            window_data_unit
        }
    }

    pub(super)fn from_window_data(window_data:WindowData)->Self{
        Self{
            window_data_unit:Some(Box::new(window_data))
        }
    }

    pub(super)const fn none()->Self{
        Self{
            window_data_unit:None
        }
    }

    pub(super)const fn as_window_data(&self)->Option<&WindowData>{
        match &self.window_data_unit{
            Some(boxed_window_data)=>Some(boxed_window_data),
            None=>None
        }
    }

    pub(super)fn as_window_data_mut(&mut self)->Option<&mut WindowData>{
        self.window_data_unit.as_deref_mut()
    }

    pub(super)const fn take_window_data_unit(&mut self)->Option<Box<WindowData>>{
        self.window_data_unit.take()
    }

    pub(super)const fn is_none(&self)->bool{
        self.window_data_unit.is_none()
    }

    pub(super)const fn is_some(&self)->bool{
        self.window_data_unit.is_some()
    }

    pub(super)fn delete(&mut self)->&mut Self{
        self.window_data_unit=None;
        self
    }
}

#[derive(Debug,Clone,Copy)]
pub struct Window{
    window_id:WindowId<usize>
}

#[derive(Debug,Clone,Copy)]
pub enum WindowError{
    DeletedWindow{window_id:usize},
    UnexpectedOutOfBounds{window_index:usize,window_registry_len:usize}
}

pub type WindowResult<T>=Result<T,WindowError>;

impl Window{
    pub(super)const fn get_window_id(&self)->WindowId<usize>{
        self.window_id
    }

    pub(super)const fn get_raw_window_id(&self)->usize{
        self.get_window_id().get_id()
    }
}

impl Window{
    pub fn new(window_config:WindowConfig,window_commands:WindowCommands)->Self{
        let window_index:usize;
        let window_data:WindowData=WindowData::new(false,window_config,window_commands);
        let window_data_unit:WindowDataUnit=WindowDataUnit::from_window_data(window_data);
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            window_index=window_registry_write_guard.len();
            //
            window_registry_write_guard.push(window_data_unit);
        }
        Self{window_id:WindowId::new(window_index)}
    }

    pub fn new_default()->Self{
        Self::new(
            WindowConfig::new_default(),
            WindowCommands::new_empty()
        )
    }

    pub fn delete(&self)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            if window_data_unit.is_none(){
                return Err(WindowError::DeletedWindow{window_id:window_index})
            };
            //
            window_data_unit.delete();
        }
        Ok(self)
    }

    pub fn is_deleted(&self)->WindowResult<bool>{
        let window_index:usize=self.get_raw_window_id();
        let is_deleted:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_deleted=window_data_unit.is_none()
        }
        Ok(is_deleted)
    }

    pub fn is_out_of_bounds(&self)->bool{
        let window_index:usize=self.get_raw_window_id();
        let is_out_of_bounds:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            is_out_of_bounds=match window_registry_read_guard.get(window_index){
                Some(_)=>false,
                None=>true
            }
        }
        is_out_of_bounds
    }

    pub fn is_valid(&self)->bool{
        let window_index:usize=self.get_raw_window_id();
        let is_valid:bool;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return false
            };
            //
            is_valid=window_data_unit.is_some()
        }
        is_valid
    }
}