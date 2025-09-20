use std::collections::HashMap;

pub fn practice_hashmap() {
    let mut mp = HashMap::new();

    mp.insert("a", 1);
    mp.insert("b", 2);
    mp.insert("c", 3);
    mp.insert("d", 4);
    mp.insert("e", 5);
    mp.insert("f", 6);

    for i in mp.iter() {
        if i.0 == &"c" {
            println!("value of c {:?}", i.1);
        }
    };
}
