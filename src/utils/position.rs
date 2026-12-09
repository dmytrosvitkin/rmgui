#[derive(Clone,Copy)]
pub struct Position<T>{
    x:T,
    y:T
}

impl<T:Copy>Position<T>{
    pub const fn new(x:T,y:T)->Self{
        Self{
            x,
            y
        }        
    }

    pub const fn get_x(&self)->T{
        self.x
    }

    pub const fn get_y(&self)->T{
        self.x
    }

    pub const fn as_x(&self)->&T{
        &self.x
    }

    pub const fn as_x_mut(&mut self)->&mut T{
        &mut self.x
    }

    pub const fn as_y(&self)->&T{
        &self.y
    }

    pub const fn as_y_mut(&mut self)->&mut T{
        &mut self.y
    }

    pub const fn set_x(&mut self,x:T)->&mut Self{
        self.x=x;
        self
    }

    pub const fn set_y(&mut self,y:T)->&mut Self{
        self.y=y;
        self
    }

    pub const fn set_x_y(&mut self,x:T,y:T)->&mut Self{
        self
            .set_x(x)
            .set_y(y)
    }
}