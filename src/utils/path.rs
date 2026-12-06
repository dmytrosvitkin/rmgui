#[derive(Clone)]
pub(crate)struct Path{
    path:String
}

impl Path{
    pub(crate)const fn new(path:String)->Self{
        Self{
            path
        }
    }

    pub(crate)const fn as_str(&self)->&str{
        self.path.as_str()
    }

    pub(crate)fn get_path(&self)->String{
        self.path.clone()
    }

    pub(crate)fn set_path(&mut self,path:String)->&mut Self{
        self.path=path;
        self
    }
}