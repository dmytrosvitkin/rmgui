pub type Command=Box<dyn FnMut()+Send+Sync+'static>;

pub(crate)fn some_box_command<C:FnMut()+Send+Sync+'static>(command:C)->Option<Command>{
    Some(Box::new(command))
}