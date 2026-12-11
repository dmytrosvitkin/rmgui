use crate::Window;
use crate::utils::bytes::Bytes;
use crate::utils::path::Path;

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
    pub fn get_window_icons(){}

    pub fn set_window_icons(){}

    pub fn get_titlebar_icon(){}

    pub fn set_titlebar_icon(){}

    pub fn get_taskbar_icon(){}

    pub fn set_taskbar_icon(){}
}