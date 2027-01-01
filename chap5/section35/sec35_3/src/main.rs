use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Parent {
    name: String,
    child: RefCell<Option<Rc<Child>>>,
}
impl Drop for Parent {
    fn drop(&mut self) { println!("drop {}", self.name); }
}

struct Child {
    name: String,
    parent: Weak<Parent>,
}
impl Drop for Child {
    fn drop(&mut self) { println!("drop {}", self.name); }
}

fn main() {
    let parent = Rc::new(Parent {
        name: String::from("parent"),
        child: RefCell::new(None),
    });

    let child = Rc::new(Child {
        name: String::from("child"),
        parent: Rc::downgrade(&parent),
    });

    *parent.child.borrow_mut() = Some(Rc::clone(&child));

    println!("parent = {}", parent.name);
    println!("child = {}", child.name);

    if let Some(p) = child.parent.upgrade() {
        println!("child's parent = {}", p.name);
    }

    println!(
        "parent strong_count = {}",
        Rc::strong_count(&parent)
    );

    drop(child);
    drop(parent);

    println!("parent and child dropped");
}