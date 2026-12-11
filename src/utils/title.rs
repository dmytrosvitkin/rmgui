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

impl Title{// str conversions.
    pub fn from_str(str:&str)->Self{
        Self::new(str.into())
    }

    pub fn from_string(string:String)->Self{
        Self::new(string.into())
    }

    pub const fn as_str(&self)->&str{
        &self.boxed_str
    }

    pub fn to_string(&self)->String{
        self.boxed_str.clone().into()
    }

    pub const fn get_str(&self)->&str{
        &*self.boxed_str
    }

    pub fn get_string(&self)->String{
        self.get_str().to_owned()
    }

    pub fn set_str(&mut self,str:&str)->&mut Self{
        self.boxed_str=Box::from(str);
        self
    }

    pub fn set_string(&mut self,string:String)->&mut Self{
        self.boxed_str=Box::from(string);
        self
    }
}