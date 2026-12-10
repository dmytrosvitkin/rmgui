#[derive(Clone,Copy)]
pub struct Position<T>{
    prime_x:T,
    prime_y:T
}

impl<T:Copprime_y>Position<T>{
    pub const fn new(prime_x:T,prime_y:T)->Self{
        Self{
            prime_x,
            prime_y
        }        
    }

    pub const fn as_prime_x(&self)->&T{
        &self.prime_x
    }

    pub const fn as_prime_y(&self)->&T{
        &self.prime_y
    }

    pub const fn as_prime_x_mut(&mut self)->&mut T{
        &mut self.prime_x
    }

    pub const fn as_prime_y_mut(&mut self)->&mut T{
        &mut self.prime_y
    }

    pub const fn get_prime_x(&self)->T{
        self.prime_x
    }

    pub const fn get_prime_y(&self)->T{
        self.prime_x
    }

    pub const fn set_prime_x(&mut self,prime_x:T)->&mut Self{
        self.prime_x=prime_x;
        self
    }

    pub const fn set_prime_y(&mut self,prime_y:T)->&mut Self{
        self.prime_y=prime_y;
        self
    }
}