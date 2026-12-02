pub(super)struct Size<T>{
    width:T,
    height:T
}

pub(super)struct Sizes<T>{
    size:Size<T>,
    min_size:Size<T>,
    max_size:Size<T>
}