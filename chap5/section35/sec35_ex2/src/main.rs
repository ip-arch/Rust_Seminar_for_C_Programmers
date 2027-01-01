use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Parent {
    name: String,
    child: RefCell<Option<Rc<Child>>>,
}

struct Child {
    name: String,
    parent: Weak<Parent>,
}

fn main() {
    // 親を生成する
    let parent = Rc::new(Parent {
        name: String::from("parent"),
        child: RefCell::new(None),
    });

    // 親への弱参照を作る
    let child = Rc::new(Child {
        name: String::from("child"),
        parent: Rc::downgrade(&parent),
    });

    // 親が子を所有する
    *parent.child.borrow_mut() = Some(Rc::clone(&child));

    println!("child = {}", child.name);

    // 弱参照から親を参照する
    if let Some(p) = child.parent.upgrade() {
        println!("parent = {}", p.name);
    }

    println!(
        "strong_count = {}",
        Rc::strong_count(&parent)
    );
    println!(
    "before drop: weak strong_count = {}",
    child.parent.strong_count()
    );

    // 親を破棄する
    drop(parent);

    // 弱参照先の状態を確認する
    println!(
        "after drop: strong_count = {}",
        child.parent.strong_count()
    );

    // 弱参照から親を参照できるか確認する
    match child.parent.upgrade() {
        Some(p) => println!("parent = {}", p.name),
        None => println!("parent has been dropped"),
    }

    println!("child = {}", child.name);
}