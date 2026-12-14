#![allow(unused)]

use rmgui::*;

#[test]
fn test(){
    let window_1:Window=Window::new_default();
    let window_2:Window=window_1.clone();
    println!("{}",window_1.is_deleted().unwrap());

    let _=window_1.delete();
    println!("{}",window_2.is_deleted().unwrap());

    let _=window_2.set_close_button(false);
    if let Err(_)=window_1.get_close_button(){
        println!("B")
    }
}

