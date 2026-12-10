#[derive(Clone)]
pub(super)struct WindowTitle{
        title:Box<str>
}

impl WindowTitle{
    pub(super)const fn new(title:Box<str>)->Self{
        Self{
            title
        }
    }

    pub(super)fn from_str(title_str:&str)->Self{
        Self::new(title_str.into())
    }

    pub(super)fn get_title(&self)->Box<str>{
        self.title.clone()
    }
    
    pub const fn as_title(){}

    pub(super)const fn as_str(&self)->&str{
        &self.title
    }

    pub const fn as_str_mut(&mut self)->&mut str{
        &mut self.title
    }

    pub(super)fn to_string(&self)->String{
        self.get_title().into_string()
    }

    pub(super)fn set_title(&mut self,title:Box<str>)->&mut Self{
        self.title=title;
        self
    }

    pub(super)fn set_title_str(&mut self,title_str:&str)->&mut Self{
        self.title=title_str.into();
        self
    }
}