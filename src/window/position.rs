use crate::utils::integer_traits::Integer;

pub(super)struct Position<T>{
    x:T,
    y:T
}

impl<T:Copy>Position<T>{
    pub(super)const fn new(x:T,y:T)->Self{
        Self{
            x,
            y
        }        
    }

    pub(super)const fn get_x(&self)->T{
        self.x
    }

    pub(super)const fn get_y(&self)->T{
        self.x
    }

    pub(super)const fn get_x_y(&self)->[T;2]{
        [
            self.x,
            self.y
        ]
    }

    pub(super)const fn set_x(&mut self,x:T)->&mut Self{
        self.x=x;
        self
    }

    pub(super)const fn set_y(&mut self,y:T)->&mut Self{
        self.y=y;
        self
    }

    pub(super)const fn set_x_y(&mut self,x:T,y:T)->&mut Self{
        self.x=x;
        self.y=y;
        self
    }
}

impl<T:Integer>Position<T>{
    pub(super)const fn zero()->Self{
        Self::new(
            T::ZERO,
            T::ZERO
        )
    }
}