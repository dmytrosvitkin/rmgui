#[derive(Clone)]
pub struct Path{
    path:Box<str>
}

impl Path{
    pub const fn new(path:Box<str>)->Self{
        Self{
            path
        }
    }

    pub fn from_str(path_str:&str)->Self{
        Self::new(path_str.into())
    }

    pub fn get_path(&self)->Box<str>{
        self.path.clone()
    }

    pub const fn as_boxed_str(&self)->&Box<str>{
        &self.path
    }

    pub const fn as_boxed_str_mut(&mut self)->&mut Box<str>{
        &mut self.path
    }
    
    pub const fn as_str(&self)->&str{
        &self.path
    }

    pub const fn as_str_mut(&mut self)->&mut str{
        &mut self.path
    }

    pub fn to_string(&self)->String{
        self.get_path().into_string()
    }

    pub fn set_path(&mut self,path:Box<str>)->&mut Self{
        self.path=path;
        self
    }

    pub fn set_path_str(&mut self,path_str:&str)->&mut Self{
        self.path=path_str.into();
        self
    }
}