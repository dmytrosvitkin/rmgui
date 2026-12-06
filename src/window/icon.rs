use crate::utils::bytes::Bytes;
use crate::utils::path::Path;

#[derive(Clone)]
pub(super)struct Icon{
    icon_source:IconSource
}

#[derive(Clone)]
pub(super)enum IconSource{
    IconPath(Path),
    IconBytes(Bytes)
}

impl Icon{
    pub(super)const fn new(icon_source:IconSource)->Self{
        Self{
            icon_source
        }
    }
}

#[derive(Clone)]
pub(super)struct WindowIcons{
    titlebar_icon:Option<Icon>,
    taskbar_icon:Option<Icon>
}

impl WindowIcons{
    pub(super)const fn new(titlebar_icon:Option<Icon>,taskbar_icon:Option<Icon>)->Self{
        Self{
            titlebar_icon,
            taskbar_icon
        }
    }

    pub(super)fn get_titlebar_icon(&self)->Option<Icon>{////
        self.titlebar_icon.clone()
    }
}