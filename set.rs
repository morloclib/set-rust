// Set a is a BTreeSet: elements are ordered, as in the C++ std::set, so
// toList, the wire form and folds visit elements in ascending order.

use std::collections::BTreeSet;

pub fn morloc_set_pack<A: Ord + Clone>(xs: &[A]) -> BTreeSet<A> {
    xs.iter().cloned().collect()
}

pub fn morloc_set_unpack<A: Clone>(s: &BTreeSet<A>) -> Vec<A> {
    s.iter().cloned().collect()
}

pub fn morloc_set_empty<A: Ord>() -> BTreeSet<A> {
    BTreeSet::new()
}

pub fn morloc_set_singleton<A: Ord + Clone>(x: &A) -> BTreeSet<A> {
    let mut s = BTreeSet::new();
    s.insert(x.clone());
    s
}

pub fn morloc_set_from_list<A: Ord>(xs: Vec<A>) -> BTreeSet<A> {
    xs.into_iter().collect()
}

pub fn morloc_set_to_list<A>(s: BTreeSet<A>) -> Vec<A> {
    s.into_iter().collect()
}

pub fn morloc_set_member<A: Ord>(x: &A, s: &BTreeSet<A>) -> bool {
    s.contains(x)
}

pub fn morloc_set_size<A>(s: &BTreeSet<A>) -> u64 {
    s.len() as u64
}

pub fn morloc_set_length<A>(s: &BTreeSet<A>) -> i64 {
    s.len() as i64
}

pub fn morloc_set_insert<A: Ord + Clone>(x: &A, mut s: BTreeSet<A>) -> BTreeSet<A> {
    s.insert(x.clone());
    s
}

pub fn morloc_set_delete<A: Ord>(x: &A, mut s: BTreeSet<A>) -> BTreeSet<A> {
    s.remove(x);
    s
}

pub fn morloc_set_union<A: Ord + Clone>(mut a: BTreeSet<A>, b: &BTreeSet<A>) -> BTreeSet<A> {
    a.extend(b.iter().cloned());
    a
}

pub fn morloc_set_append<A: Ord + Clone>(a: &BTreeSet<A>, b: &BTreeSet<A>) -> BTreeSet<A> {
    a.union(b).cloned().collect()
}

pub fn morloc_set_intersection<A: Ord + Clone>(a: &BTreeSet<A>, b: &BTreeSet<A>) -> BTreeSet<A> {
    a.intersection(b).cloned().collect()
}

pub fn morloc_set_difference<A: Ord>(mut a: BTreeSet<A>, b: &BTreeSet<A>) -> BTreeSet<A> {
    a.retain(|x| !b.contains(x));
    a
}

pub fn morloc_set_symmetric_difference<A: Ord + Clone>(a: &BTreeSet<A>, b: &BTreeSet<A>) -> BTreeSet<A> {
    a.symmetric_difference(b).cloned().collect()
}

pub fn morloc_set_is_subset<A: Ord>(a: &BTreeSet<A>, b: &BTreeSet<A>) -> bool {
    a.is_subset(b)
}

pub fn morloc_set_is_disjoint<A: Ord>(a: &BTreeSet<A>, b: &BTreeSet<A>) -> bool {
    a.is_disjoint(b)
}

pub fn morloc_set_filter<A: Ord, F: Fn(&A) -> bool>(f: F, mut s: BTreeSet<A>) -> BTreeSet<A> {
    s.retain(|x| f(x));
    s
}

pub fn morloc_set_map<A, B: Ord, F: Fn(&A) -> B>(f: F, s: &BTreeSet<A>) -> BTreeSet<B> {
    s.iter().map(|x| f(x)).collect()
}

pub fn morloc_set_fold<A, B: Clone, F: Fn(&B, &A) -> B>(f: F, init: &B, s: &BTreeSet<A>) -> B {
    s.iter().fold(init.clone(), |acc, x| f(&acc, x))
}

pub fn morloc_set_fold1<A: Clone, F: Fn(&A, &A) -> A>(f: F, s: &BTreeSet<A>) -> A {
    morloc_set_safe_fold1(f, s).unwrap_or_else(|| rustmorloc::morloc_throw("fold1: empty set"))
}

pub fn morloc_set_safe_fold1<A: Clone, F: Fn(&A, &A) -> A>(f: F, s: &BTreeSet<A>) -> Option<A> {
    let mut it = s.iter();
    let mut acc = it.next()?.clone();
    for x in it {
        acc = f(&acc, x);
    }
    Some(acc)
}

pub fn morloc_set_mconcat<A: Ord + Clone>(xss: &[BTreeSet<A>]) -> BTreeSet<A> {
    xss.iter().flat_map(|s| s.iter().cloned()).collect()
}
