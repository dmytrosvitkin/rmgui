use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::utils::{Path,Bytes};
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone)]
pub enum IconSource{
    IconPath(Path),
    IconBytes(Bytes)
}

impl IconSource{
    pub const fn from_path(icon_path:Path)->Self{
        Self::IconPath(icon_path)
    }

    pub fn from_path_str(icon_path_str:&str)->Self{
        Self::IconPath(Path::from_str(icon_path_str))
    }

    pub const fn from_bytes(icon_bytes:Bytes)->Self{
        Self::IconBytes(icon_bytes)
    }

    pub fn from_bytes_slice(bytes_slice:&[u8])->Self{
        Self::IconBytes(Bytes::from_slice(bytes_slice))
    }
} 

#[derive(Clone)]
pub struct Icon{
    icon_source:IconSource
}

impl Icon{
    pub const fn new(icon_source:IconSource)->Self{
        Self{
            icon_source
        }
    }

    pub const fn as_icon_source(&self)->&IconSource{
        &self.icon_source
    }

    pub const fn as_icon_source_mut(&mut self)->&mut IconSource{
        &mut self.icon_source
    }

    pub fn get_icon_source(&self)->IconSource{
        self.icon_source.clone()
    }

    pub fn set_icon_source(&mut self,icon_source:IconSource)->&mut Self{
        self.icon_source=icon_source;
        self
    }
}

#[derive(Clone)]
pub struct WindowIcons{
    titlebar_icon:Option<Icon>,
    taskbar_icon:Option<Icon>
}

impl WindowIcons{
    pub const fn new(titlebar_icon:Option<Icon>,taskbar_icon:Option<Icon>)->Self{
        Self{
            titlebar_icon,
            taskbar_icon
        }
    }

    pub const fn as_titlebar_icon(&self)->&Option<Icon>{
        &self.titlebar_icon
    }

    pub const fn as_taskbar_icon(&self)->&Option<Icon>{
        &self.taskbar_icon
    }

    pub const fn as_titlebar_icon_mut(&mut self)->&mut Option<Icon>{
        &mut self.titlebar_icon
    }

    pub const fn as_taskbar_icon_mut(&mut self)->&mut Option<Icon>{
        &mut self.taskbar_icon
    }

    pub fn get_titlebar_icon(&self)->Option<Icon>{
        self.titlebar_icon.clone()
    }

    pub fn get_taskbar_icon(&self)->Option<Icon>{
        self.taskbar_icon.clone()
    }

    pub fn set_titlebar_icon(&mut self,titlebar_icon:Option<Icon>)->&mut Self{
        self.titlebar_icon=titlebar_icon;
        self
    }

    pub fn set_taskbar_icon(&mut self,taskbar_icon:Option<Icon>)->&mut Self{
        self.taskbar_icon=taskbar_icon;
        self
    }
}

impl Window{
    pub fn get_window_icons(&self)->WindowResult<WindowIcons>{
        let window_index:usize=self.get_raw_window_id();
        let window_icons:WindowIcons;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_icons=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().get_window_icons(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_icons)
    }

    pub fn set_window_icons(&self,window_icons:WindowIcons)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().set_window_icons(window_icons);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_titlebar_icon(&self)->WindowResult<Option<Icon>>{
        let window_index:usize=self.get_raw_window_id();
        let titlebar_icon:Option<Icon>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            titlebar_icon=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_icons().get_titlebar_icon(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(titlebar_icon)
    }

    pub fn set_titlebar_icon(&self,titlebar_icon:Option<Icon>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_icons_mut().set_titlebar_icon(titlebar_icon);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_taskbar_icon(&self)->WindowResult<Option<Icon>>{
        let window_index:usize=self.get_raw_window_id();
        let taskbar_icon:Option<Icon>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<super::WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            taskbar_icon=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.as_window_config().as_window_icons().get_taskbar_icon(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(taskbar_icon)
    }

    pub fn set_taskbar_icon(&self,taskbar_icon:Option<Icon>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.as_window_config_mut().as_window_icons_mut().set_taskbar_icon(taskbar_icon);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}