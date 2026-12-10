use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::{WindowConfig, window::Id, window_config};

static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());
const WR_POISONED:&str="[!] WINDOW_REGISTRY POISONED";

#[derive(Clone)]
struct WindowData{
    is_running:bool,
    //(super)
    window_config:WindowConfig
}

impl WindowData{
    pub const fn new(is_running:bool,window_config:WindowConfig)->Self{
        Self{
            is_running,
            //
            window_config
        }
    }

    pub fn new_default()->Self{
        Self{
            is_running:false,
            window_config:WindowConfig::new_default()
        }
    }

    pub const fn as_is_running(&self)->&bool{
        &self.is_running
    }

    pub const fn as_window_config(&self)->&WindowConfig{
        &self.window_config
    }

    pub const fn as_is_running_mut(&mut self)->&mut bool{
        &mut self.is_running
    }

    pub const fn as_window_config_mut(&mut self)->&mut WindowConfig{
        &mut self.window_config
    }

    pub const fn is_running(&self)->bool{
        self.is_running
    }

    pub fn get_window_config(&self)->WindowConfig{
        self.window_config.clone()
    }

    pub const fn change_is_running(&mut self,is_running:bool)->&mut Self{
        self.is_running=is_running;
        self
    }

    pub fn set_window_config(&mut self,window_config:WindowConfig)->&mut Self{
        self.window_config=window_config;
        self
    }
}

#[derive(Clone)]
struct WindowDataUnit{
    window_data_unit:Option<Box<WindowData>>
}

impl WindowDataUnit{
    const fn new(window_data_unit:Option<Box<WindowData>>)->Self{
        Self{
            window_data_unit
        }
    }

    fn from_window_data(window_data:WindowData)->Self{
        Self{
            window_data_unit:Some(Box::new(window_data))
        }
    }

    const fn none()->Self{
        Self{
            window_data_unit:None
        }
    }

    const fn as_window_data(&self)->Option<&WindowData>{
        match &self.window_data_unit{
            Some(boxed_window_data)=>Some(boxed_window_data),
            None=>None
        }
    }

    fn as_window_data_mut(&mut self)->Option<&mut WindowData>{
        self.window_data_unit.as_deref_mut()
    }

    fn get_window_data_unit(&self)->Option<Box<WindowData>>{
        self.window_data_unit.clone()
    }

    const fn take_window_data_unit(&mut self)->Option<Box<WindowData>>{
        self.window_data_unit.take()
    }

    const fn is_none(&self)->bool{
        self.window_data_unit.is_none()
    }

    const fn is_some(&self)->bool{
        self.window_data_unit.is_some()
    }

    fn delete(&mut self)->&mut Self{
        self.window_data_unit=None;
        self
    }

    fn set_window_data_unit(&mut self,window_data_unit:Option<Box<WindowData>>)->&mut Self{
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
    const fn get_window_id(&self)->Id<usize>{
        self.window_id
    }

    const fn get_raw_window_id(&self)->usize{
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

impl Window{
    pub fn get_window_title(){}

    pub fn set_window_title(){}

    pub fn get_window_icons(){}

    pub fn set_window_isons(){}

    pub fn get_titlebat_icon(){}

    pub fn set_titlebar_icon(){}

    pub fn get_taskbar_icon(){}

    pub fn set_taskbar_icon(){}

    pub fn get_window_geometry(){}

    pub fn set_window_geometry(){}

    pub fn get_window_size(){}

    pub fn set_window_size(){}

    pub fn get_size(){}

    pub fn set_size(){}

    pub fn get_min_size(){}

    pub fn set_min_size(){}

    pub fn get_max_size(){}

    pub fn set_max_size(){}

    pub fn is_resizable(){}

    pub fn change_is_resizable(){}

    pub fn get_window_position(){}

    pub fn set_window_position(){}

    pub fn get_position(){}

    pub fn set_position(){}

    pub fn get_window_visibility_setting(){}

    pub fn set_window_visibility_setting(){}

    pub fn get_window_decoration_setting(){}

    pub fn set_window_decoration_setting(){}

    pub fn is_decorated(){}

    pub fn change_is_decorated(){}

    pub fn get_window_titlebar_buttons(){}

    pub fn set_window_titlebar_buttons(){}

    pub fn get_minimize_button(){}

    pub fn set_minimize_button(){}

    pub fn get_maximize_button(){}

    pub fn set_maximize_button(){}

    pub fn get_close_button(){}

    pub fn set_close_button(){}
}