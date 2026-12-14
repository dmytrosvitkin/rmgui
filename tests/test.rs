#![allow(unused)]

use rmgui::*;

#[test]
fn test(){
    let window_1:Window=Window::new_default();
    println!("{}",window_1.is_deleted().unwrap());

    //let _=window_1.delete();
    println!("{}",window_1.is_deleted().unwrap());

    let _=window_1.set_close_button(false);
    if let Err(_)=window_1.get_close_button(){
        println!("B")
    }
}

