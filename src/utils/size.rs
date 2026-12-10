use super::min_max_u32::*;

#[cfg(feature="half_max_size")]
const HALF_U32:u32=u32::MAX/2;

#[derive(Clone,Copy)]
pub struct Size<T>{
    prime_width:T,
    prime_height:T
}

impl<T:Copy>Size<T>{
    pub const fn new(prime_width:T,prime_height:T)->Self{
        Self{
            prime_width,
            prime_height
        }
    }

    pub const fn as_prime_width(&self)->&T{
        &self.prime_width
    }

    pub const fn as_prime_height(&self)->&T{
        &self.prime_height
    }

    pub const fn as_prime_width_mut(&mut self)->&mut T{
        &mut self.prime_width
    }

    pub const fn as_prime_height_mut(&mut self)->&mut T{
        &mut self.prime_height
    }

    pub const fn get_prime_width(&self)->T{
        self.prime_width
    }

    pub const fn get_prime_height(&self)->T{
        self.prime_height
    }

    pub const fn set_prime_width(&mut self,prime_width:T)->&mut Self{
        self.prime_width=prime_width;
        self
    }

    pub const fn set_prime_height(&mut self,prime_height:T)->&mut Self{
        self.prime_height=prime_height;
        self
    }
}

impl Size<u32>{
    pub const fn new_min()->Self{
        Self::new(
            u32::MIN,
            u32::MIN
        )
    }

    pub const fn new_max()->Self{
        Self::new(
            u32::MAX,
            u32::MAX
        )
    }

    pub const fn is_min(&self)->Size<bool>{
        Size::new(
            self.get_prime_width()==0,
            self.get_prime_height()==0
        )
    }

    #[cfg(feature="half_max_size")]
    pub const fn is_max(&self)->Size<bool>{
        Size::new(
            self.get_prime_width()>HALF_U32,
            self.get_prime_height()>HALF_U32
        )
    }

    #[cfg(not(feature="half_max_size"))]
    pub const fn is_max(&self)->Size<bool>{
        Size::new(
            self.get_prime_width()==u32::MAX,
            self.get_prime_height()==u32::MAX
        )
    }

    pub const fn min_bound(&self,min_bound:Size<u32>)->Self{
        Self::new(
            max_u32(self.get_prime_width(),min_bound.get_prime_width()),
            max_u32(self.get_prime_height(),min_bound.get_prime_height())
        )
    }

    pub const fn max_bound(&self,max_bound:Size<u32>)->Self{
        Self::new(
            min_u32(self.get_prime_width(),max_bound.get_prime_width()),
            min_u32(self.get_prime_height(),max_bound.get_prime_height())
        )
    }

    pub const fn min_bound_mut(&mut self,min_bound:Size<u32>)->&mut Self{
        self.set_prime_width(max_u32(self.get_prime_width(),min_bound.get_prime_width()));
        self.set_prime_height(max_u32(self.get_prime_height(),min_bound.get_prime_height()))
    }

    pub const fn max_bound_mut(&mut self,max_bound:Size<u32>)->&mut Self{
        self.set_prime_width(min_u32(self.get_prime_width(),max_bound.get_prime_width()));
        self.set_prime_height(min_u32(self.get_prime_height(),max_bound.get_prime_height()))
    }

    pub const fn is_smaller_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_prime_width()<another_size.get_prime_width(),
            self.get_prime_height()<another_size.get_prime_height()
        )
    }
    
    pub const fn is_larger_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_prime_width()>another_size.get_prime_width(),
            self.get_prime_height()>another_size.get_prime_height()
        )
    }

    pub const fn is_smaller_equal_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_prime_width()<=another_size.get_prime_width(),
            self.get_prime_height()<=another_size.get_prime_height()
        )
    }

    pub const fn is_larger_equal_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_prime_width()>=another_size.get_prime_width(),
            self.get_prime_height()>=another_size.get_prime_height()
        )
    }

    pub const fn is_equal_to(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_prime_width()==another_size.get_prime_width(),
            self.get_prime_height()==another_size.get_prime_width()
        )
    }
}

impl Size<bool>{
    pub const fn are_all_true(&self)->bool{
        self.get_prime_width()&&
        self.get_prime_height()
    }

    pub const fn is_any_true(&self)->bool{
        self.get_prime_width()||
        self.get_prime_height()
    }

    pub const fn are_all_false(&self)->bool{
        !self.is_any_true()
    }

    pub const fn is_any_false(&self)->bool{
        !self.are_all_true()
    }
}