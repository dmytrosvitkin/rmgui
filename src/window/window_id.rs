#[derive(Debug,Clone,Copy)]
pub(super)struct WindowId<T:Copy>{
    id:T
}

impl<T:Copy>WindowId<T>{
    pub(super)const fn new(id:T)->Self{
        Self{
            id
        }
    }

    pub(super)const fn get_id(&self)->T{
        self.id
    }

    pub(super)const fn set_id(&mut self,id:T)->&mut Self{
        self.id=id;
        self
    }
}