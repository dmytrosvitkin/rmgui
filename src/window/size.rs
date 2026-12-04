use crate::utils::integer_traits::UnsignedInteger;

#[derive(Clone,Copy)]
pub(super)struct Size<T>{
    width:T,
    height:T
}

impl<T:Copy>Size<T>{
    pub(super)const fn new(width:T,height:T)->Self{
        Self{
            width,
            height
        }
    }

    pub(super)const fn get_width(&self)->T{
        self.width
    }

    pub(super)const fn get_height(&self)->T{
        self.height
    }

    pub(super)const fn get_width_height(&self)->[T;2]{
        [
            self.width,
            self.height
        ]
    }

    pub(super)const fn set_width(&mut self,width:T)->&mut Self{
        self.width=width;
        self
    }

    pub(super)const fn set_height(&mut self,height:T)->&mut Self{
        self.height=height;
        self
    }

    pub(super)const fn set_width_height(&mut self,width:T,height:T)->&mut Self{
        self.width=width;
        self.height=height;
        self
    }
}

impl<T:UnsignedInteger>Size<T>{
    pub(super)const fn zero()->Self{
        Self::new(
            T::ZERO,
            T::ZERO
        )
    }
}

#[derive(Clone,Copy)]
pub(super)struct WindowSize<T>{
    size:Size<T>,
    min_size:Size<T>,
    max_size:Size<T>
}

impl<T:Copy>WindowSize<T>{
    pub(super)const fn new(size:Size<T>,min_size:Size<T>,max_size:Size<T>)->Self{
        Self{
            size,
            min_size,
            max_size
        }
    }

    pub(super)const fn get_size(&self)->Size<T>{
        self.size
    }

    pub(super)const fn get_min_size(&self)->Size<T>{
        self.min_size
    }

    pub(super)const fn get_max_size(&self)->Size<T>{
        self.max_size
    }

    pub(super)const fn get_all_sizes(&self)->[Size<T>;3]{
        [
            self.get_size(),
            self.get_min_size(),
            self.get_max_size()
        ]
    }

    pub(super)const fn set_size(&mut self,size:Size<T>)->&mut Self{
        self.size=size;
        self
    }

    pub(super)const fn set_min_size(&mut self,min_size:Size<T>)->&mut Self{
        self.min_size=min_size;
        self
    }

    pub(super)const fn set_max_size(&mut self,max_size:Size<T>)->&mut Self{
        self.max_size=max_size;
        self
    }

    pub(super)const fn set_all_sizes(&mut self,size:Size<T>,min_size:Size<T>,max_size:Size<T>)->&mut Self{
        self
            .set_size(size)
            .set_min_size(min_size)
            .set_max_size(max_size)
    }
}