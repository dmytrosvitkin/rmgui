#[derive(Clone)]
pub struct Title{
    boxed_str:Box<str>
}

impl Title{
    pub const fn new(boxed_str:Box<str>)->Self{
        Self{
            boxed_str
        }
    }

    pub const fn as_boxed_str(&self)->&Box<str>{
        &self.boxed_str
    }

    pub const fn as_boxed_str_mut(&mut self)->&mut Box<str>{
        &mut self.boxed_str
    }

    pub fn get_boxed_str(&self)->Box<str>{
        self.boxed_str.clone()
    }

    pub fn set_boxed_str(&mut self,boxed_str:Box<str>){
        self.boxed_str=boxed_str.clone()
    }
}