mod btree;
use crate::btree::*;
use std::fmt::Display;

fn main() {
    let values = vec![50, 30, 70, 20, 40, 60, 80, 30, 50, 50, 10, 25];

    println!("inserting values: {:?}", values);
    let tree: BTree<i32> = {
        let mut tmp = BTree::new();
        for value in values { tmp.insert(value); }
        tmp
    };
    println!("{}", display_tree(&tree));

    println!("frequency queries:");
    for query in [10, 30, 50, 90] {
        println!("  frequency of {}: {}", query, tree.freq(&query));
    }
    println!();

    println!("inorder traversal (value, freq):");
    for (value, freq) in tree.inorder() {
        println!("  ({}, {})", value, freq);
    }
    println!();

    println!("using iterator to print values in order:");
    print!("  ");
    for value in tree.iter() {
        print!("{}, ", value);
    }
    println!("\x08\x08  \x08\x08");
}

fn display_tree<T>(tree: &BTree<T>) -> String
where T: Ord + Display {
    display_tree_aux(tree, "", "", true)
}

fn display_tree_aux<T>(tree: &BTree<T>, prefix: &str, child_prefix: &str, is_last: bool) -> String
where T: Ord + Display {
    if let BTree::Cons(value, freq, left, right) = tree {
        let mut result = String::new();

        let connector = if is_last { "└── " } else { "├── " };
        let freq_display = if *freq > 1 { format!(" (x{})", freq) } else { String::new() };
        result.push_str(&format!("{}{}{}{}\n", prefix, connector, value, freq_display));

        let has_left = !matches!(left.as_ref(), BTree::Nil);
        let has_right = !matches!(right.as_ref(), BTree::Nil);

        if has_left || has_right {
            let new_prefix = format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
            if has_right {
                result.push_str(&display_tree_aux(right, &new_prefix, &new_prefix, !has_left));
            }
            if has_left {
                result.push_str(&display_tree_aux(left, &new_prefix, &new_prefix, true));
            }
        }
        result
    } else { String::new() }
}
