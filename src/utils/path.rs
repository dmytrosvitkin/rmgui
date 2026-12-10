#[derive(Clone)]
pub struct Path{
    boxed_str:Box<str>
}

impl Path{
    pub const fn new(boxed_str:Box<str>)->Self{
        Self{
            boxed_str
        }
    }

    pub fn from_str(boxed_str_str:&str)->Self{
        Self::new(boxed_str_str.into())
    }

    pub fn get_boxed_str(&self)->Box<str>{
        self.boxed_str.clone()
    }

    pub const fn as_boxed_str(&self)->&Box<str>{
        &self.boxed_str
    }

    pub const fn as_boxed_str_mut(&mut self)->&mut Box<str>{
        &mut self.boxed_str
    }
    
    pub const fn as_str(&self)->&str{
        &self.boxed_str
    }

    pub const fn as_str_mut(&mut self)->&mut str{
        &mut self.boxed_str
    }

    pub fn to_string(&self)->String{
        self.get_boxed_str().into_string()
    }

    pub fn set_boxed_str(&mut self,boxed_str:Box<str>)->&mut Self{
        self.boxed_str=boxed_str;
        self
    }

    pub fn set_boxed_str_str(&mut self,boxed_str_str:&str)->&mut Self{
        self.boxed_str=boxed_str_str.into();
        self
    }
}