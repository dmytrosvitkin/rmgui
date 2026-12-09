#![allow(unused)]

use rmgui::*;

#[test]
fn test(){
    let window_1:Window=Window::new_default();

    window_1.set_min_size(Size::new(12,13)).unwrap().set_max_size(Size::new_max());

    println!("{:?}",window_1.get_min_size().unwrap().get_height());
    println!("{:?}",window_1.get_max_size().unwrap().get_width())
}

