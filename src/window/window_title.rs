use crate::{Title, Window};

#[derive(Clone)]
pub struct WindowTitle{
        title:Title
}

impl WindowTitle{
    pub const fn new(title:Title)->Self{
        Self{
            title
        }
    }

    pub const fn as_window_title(&self)->&Title{
        &self.title
    }

    pub const fn as_window_title_mut(&mut self)->&mut Title{
        &mut self.title
    }

    pub fn get_title(&self)->Title{
        self.title.clone()
    }

    pub fn set_title(&mut self,title:Title)->&mut Self{
        self.title=title;
        self
    }
}

impl Window{
    pub fn get_window_title(){}

    pub fn set_window_title(){}

    pub fn get_title(){}

    pub fn set_title(){}
}