use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::{WindowConfig, window::Id, window_config};

pub(super)static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());
pub(super)const WR_POISONED:&str="[!] WINDOW_REGISTRY POISONED";

#[derive(Clone)]
pub(super)struct WindowData{
    pub(super)is_running:bool,
    //(super)
    pub(super)window_config:WindowConfig
}

impl WindowData{
    pub(super)const fn new(is_running:bool,window_config:WindowConfig)->Self{
        Self{
            is_running,
            //
            window_config
        }
    }

    pub(super)fn new_default()->Self{
        Self{
            is_running:false,
            window_config:WindowConfig::new_default()
        }
    }

    pub(super)const fn as_is_running(&self)->&bool{
        &self.is_running
    }

    pub(super)const fn as_window_config(&self)->&WindowConfig{
        &self.window_config
    }

    pub(super)const fn as_is_running_mut(&mut self)->&mut bool{
        &mut self.is_running
    }

    pub(super)const fn as_window_config_mut(&mut self)->&mut WindowConfig{
        &mut self.window_config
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

#[derive(Clone)]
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

    pub(super)fn get_window_data_unit(&self)->Option<Box<WindowData>>{
        self.window_data_unit.clone()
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

    pub(super)fn set_window_data_unit(&mut self,window_data_unit:Option<Box<WindowData>>)->&mut Self{
        self.window_data_unit=window_data_unit;
        self
    }
}

#[derive(Debug,Clone,Copy)]
pub struct Window{
    window_id:Id<usize>
}

#[derive(Debug,Clone,Copy)]
pub enum WindowError{
    DeletedWindow{window_id:usize},
    UnexpectedOutOfBounds{window_index:usize,window_registry_len:usize}
}

pub type WindowResult<T>=Result<T,WindowError>;

impl Window{
    pub(super)const fn get_window_id(&self)->Id<usize>{
        self.window_id
    }

    pub(super)const fn get_raw_window_id(&self)->usize{
        self.get_window_id().get_id()
    }
}

impl Window{
    pub fn new(window_config:WindowConfig)->Self{
        let window_index:usize;
        let window_data:WindowData=WindowData::new(false,window_config);
        let window_data_unit:WindowDataUnit=WindowDataUnit::from_window_data(window_data);
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            window_index=window_registry_write_guard.len();
            //
            window_registry_write_guard.push(window_data_unit);
        }
        Self{window_id:Id::new(window_index)}
    }

    pub fn new_default()->Self{
        Self::new(
            WindowConfig::new_default()
        )
    }

    pub fn get_window_config(&self)->WindowResult<WindowConfig>{
        let window_index:usize=self.get_raw_window_id();
        let window_config:WindowConfig;
        {
            let window_regitsry_read_guard=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_regitsry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_regitsry_read_guard.len()})
            };
            //
            window_config=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.get_window_config(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_config)
    }

    pub fn set_window_config(&self,window_config:WindowConfig)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.set_window_config(window_config);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}