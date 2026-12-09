use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::Size;
use crate::WindowGeometry;
use crate::utils::position::Position;

use super::title::*;
use super::fullscreen::*;
use super::id::*;
use super::titlebar_buttons::*;
use super::visibility::*;
use super::icon::*;
use super::window_size::*;
use super::window_position::*;
use super::decoration::*;

static WINDOW_REGISTRY:RwLock<Vec<WindowDataUnit>>=RwLock::new(Vec::new());
const WR_POISONED:&str="[!] WINDOW_REGISTRY POISONED";

#[derive(Clone)]
struct WindowData{
    is_running:bool,

    title:Title,
    window_icons:WindowIcons,

    window_geometry:WindowGeometry,

    decoration:DecorationSetting,
    titlebar_buttons:TitlebarButtons,
    visibility:VisibilitySetting,
    fullscreen:FullscreenSetting
}

impl Default for WindowData{
    fn default()->Self{
        Self{
            is_running:false,

            title:Title::from_str(
                "New Application Window"
            ),
            window_icons:WindowIcons::new(
                None,
                None
            ),

            window_geometry:WindowGeometry::new(
                WindowSize::new(
                    Size::new(
                        800,
                        600
                    ),
                    Size::new(
                        0,
                        0
                    ),
                    Size::new(
                        u32::MAX,
                        u32::MAX
                    ),
                    Size::new(
                        true,
                        true
                    )
                ),
                WindowPosition::new(
                    Position::new(
                        0,
                        0
                    )
                )
            ),

            decoration:DecorationSetting::new(
                true
            ),
            titlebar_buttons:TitlebarButtons::new(
                true,
                true,
                true
            ),
            visibility:VisibilitySetting::new(
                false,
                false,
                true,
                true
            ),
            fullscreen:FullscreenSetting::new(
                false,
                false,
                FullscreenMode::None
            )
        }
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
    pub fn new_default()->Self{
        let window_data:WindowData=WindowData::default();
        let window_data_unit:WindowDataUnit=WindowDataUnit::from_window_data(window_data);

        let window_registry_len:usize;
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            window_registry_len=window_registry_write_guard.len();
            window_registry_write_guard.push(window_data_unit);
        }

        Self{
            window_id:Id::new(window_registry_len)
        }
    }

    pub fn get_title(&self)->WindowResult<String>{
        let window_index:usize=self.get_raw_window_id();
        let title:Title;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index:window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            title=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.title.clone(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(title.to_string())
    }

    pub fn set_title(&self,title:&str)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        let title:Title=Title::from_str(title);
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index:window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.title=title,
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_titlebar_icon(&self)->WindowResult<Option<Icon>>{
        let window_index:usize=self.get_raw_window_id();
        let titlebar_icon:Option<Icon>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            titlebar_icon=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_icons.get_titlebar_icon(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(titlebar_icon)
    }

    pub fn get_taskbar_icon(&self)->WindowResult<Option<Icon>>{
        let window_index:usize=self.get_raw_window_id();
        let titlebar_icon:Option<Icon>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            titlebar_icon=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_icons.get_titlebar_icon(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(titlebar_icon)
    }

    pub fn get_window_icons(&self)->WindowResult<WindowIcons>{
        let window_index:usize=self.get_raw_window_id();
        let window_icons:WindowIcons;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds {window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            match window_data_unit.as_window_data(){
                Some(window_data)=>window_icons=window_data.window_icons.clone(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_icons)
    }

    pub fn get_icons(&self)->WindowResult<[Option<Icon>;2]>{
        let window_icons:WindowIcons=match self.get_window_icons(){
            Ok(window_icons)=>window_icons,
            Err(window_error)=>return Err(window_error)
        };
        Ok(window_icons.get_all_icons())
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
                Some(window_data)=>{window_data.window_icons.set_titlebar_icon(titlebar_icon);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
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
                Some(window_data)=>{window_data.window_icons.set_taskbar_icon(taskbar_icon);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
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
                Some(window_data)=>window_data.window_icons=window_icons,
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn set_icons(&self,titlebar_icon:Option<Icon>,taskbar_icon:Option<Icon>)->WindowResult<&Self>{
        let window_icons:WindowIcons=WindowIcons::new(titlebar_icon,taskbar_icon);
        self.set_window_icons(window_icons)
    }

    pub fn get_size(&self)->WindowResult<Size<u32>>{
        let window_index:usize=self.get_raw_window_id();
        let size:Size<u32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_size().get_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(size)
    }

    pub fn get_min_size(&self)->WindowResult<Size<u32>>{
        let window_index:usize=self.get_raw_window_id();
        let min_size:Size<u32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            min_size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_size().get_min_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(min_size)
    }

    pub fn get_max_size(&self)->WindowResult<Size<u32>>{
        let window_index:usize=self.get_raw_window_id();
        let max_size:Size<u32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            max_size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_size().get_max_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(max_size)
    }

    pub fn get_window_size(&self)->WindowResult<WindowSize>{
        let window_index:usize=self.get_raw_window_id();
        let window_size:WindowSize;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_size=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_size(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_size)
    }

    pub fn get_sizes(&self)->WindowResult<[[u32;2];3]>{
        match self.get_window_size(){
            Ok(window_size)=>return Ok(
                window_size.get_all_sizes().map(|size:Size<u32>|size.get_width_height())
            ),
            Err(window_error)=>return Err(window_error)
        }
    }

    pub fn set_size(&self,size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.window_geometry.as_window_size_mut().set_size(size),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            };
        }
        Ok(self)
    }

    pub fn set_min_size(&self,min_size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.window_geometry.as_window_size_mut().set_min_size(min_size),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            };
        }
        Ok(self)
    }

    pub fn set_max_size(&self,max_size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.window_geometry.as_window_size_mut().set_max_size(max_size),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            };
        }
        Ok(self)
    }

    pub fn set_window_size(&self,window_size:WindowSize)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>window_data.window_geometry.set_window_size(window_size),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            };
        }
        Ok(self)
    }

    pub fn set_sizes(&self,size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.window_geometry.as_window_size_mut().set_all_sizes(size,min_size,max_size);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn is_resizable(&self)->WindowResult<Size<bool>>{
        let window_index:usize=self.get_raw_window_id();
        let is_resizable:Size<bool>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            is_resizable=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_size().is_resizable(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            };
        }
        Ok(is_resizable)
    }

    pub fn change_is_resizable(&self,is_resizable:Size<bool>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.window_geometry.as_window_size_mut().change_is_resizable(is_resizable);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn get_position(&self)->WindowResult<Position<i32>>{
        let window_index:usize=self.get_raw_window_id();
        let position:Position<i32>;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            position=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_position().get_position(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(position)
    }

    pub fn get_window_position(&self)->WindowResult<WindowPosition>{
        let window_index:usize=self.get_raw_window_id();
        let window_position:WindowPosition;
        {
            let window_registry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_read_guard.len()})
            };
            //
            window_position=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.window_geometry.get_window_position(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_position)
    }

    pub fn set_position(&self,position:Position<i32>)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.window_geometry.as_window_position_mut().set_position(position);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }

    pub fn set_window_position(&self,window_position:WindowPosition)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.window_geometry.set_window_position(window_position);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}