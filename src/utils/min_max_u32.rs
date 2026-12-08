pub(crate)const fn min_u32(a:u32,b:u32)->u32{
    let a:u64=a as u64;
    let b:u64=b as u64;
    //
    let abs_diff:u64=a.abs_diff(b);
    //
    ((a+b-abs_diff)>>1)as u32
}

pub(crate)const fn max_u32(a:u32,b:u32)->u32{
    let a:u64=a as u64;
    let b:u64=b as u64;
    //
    let abs_diff:u64=a.abs_diff(b);
    //
    ((a+b+abs_diff)>>1)as u32
}