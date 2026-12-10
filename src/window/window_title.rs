#[derive(Clone)]
pub struct WindowTitle{
        title:Box<str>
}

impl WindowTitle{
    pub const fn new(title:Box<str>)->Self{
        Self{
            title
        }
    }

    pub fn from_str(title_str:&str)->Self{
        Self::new(title_str.into())
    }

    pub fn get_title(&self)->Box<str>{
        self.title.clone()
    }
    
    pub const fn as_title(){}

    pub const fn as_str(&self)->&str{
        &self.title
    }

    pub const fn as_str_mut(&mut self)->&mut str{
        &mut self.title
    }

    pub fn to_string(&self)->String{
        self.get_title().into_string()
    }

    pub fn set_title(&mut self,title:Box<str>)->&mut Self{
        self.title=title;
        self
    }

    pub fn set_title_str(&mut self,title_str:&str)->&mut Self{
        self.title=title_str.into();
        self
    }
}