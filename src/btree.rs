use std::cmp::Ord;

pub enum BTree<T: Ord> {
    Cons(T, usize, Box<Self>, Box<Self>),
    Nil,
}

impl<T: Ord> BTree<T> {
    pub fn new() -> Self { Self::Nil }

    pub fn insert(&mut self, value: T) {
        match self {
            Self::Cons(original, freq, ..) if value == *original => { *freq += 1; },
            Self::Cons(original, _, left, _) if value < *original => left.insert(value),
            Self::Cons(_, _, _, right) => right.insert(value),
            Self::Nil => { *self = Self::Cons(value, 1, Box::new(Self::Nil), Box::new(Self::Nil)); },
        }
    }

    pub fn freq(&self, value: &T) -> usize {
        match self {
            Self::Cons(original, freq, ..) if *value == *original => *freq,
            Self::Cons(original, _, left, _) if *value < *original => left.freq(value),
            Self::Cons(_, _, _, right) => right.freq(value),
            Self::Nil => 0,
        }
    }

    pub fn inorder(&self) -> Vec<(&T, usize)> {
        match self {
            Self::Cons(value, freq, left, right) => {
                let mut acc = left.inorder();
                acc.push((value, *freq));
                acc.extend(right.inorder());
                acc
            },
            Self::Nil => Vec::new(),
        }
    }

    pub fn iter(&self) -> BTreeIter<T> { BTreeIter::new(self) }
}

pub struct BTreeIter<'a, T: Ord> {
    stack: Vec<&'a BTree<T>>,
    current: Option<&'a T>,
    remaining: usize,
}

impl<'a, T: Ord> BTreeIter<'a, T> {
    fn new(root: &'a BTree<T>) -> Self {
        let mut iter = BTreeIter {
            stack: Vec::new(),
            current: None,
            remaining: 0,
        };
        iter.push_left_path(root);
        iter
    }

    fn push_left_path(&mut self, mut node: &'a BTree<T>) {
        while let BTree::Cons(_, _, left, _) = node {
            self.stack.push(node);
            node = left;
        }
    }
}

impl<'a, T: Ord> Iterator for BTreeIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining > 0 {
            self.remaining -= 1;
        } else if let Some(BTree::Cons(value, freq, _, right)) = self.stack.pop() {
            self.current = Some(value);
            self.remaining = *freq - 1;
            self.push_left_path(right);
        } else {
            return None;
        }
        self.current
    }
}
