use crate::prelude::*;

#[cfg(feature = "smallvec1")]
#[test]
fn smallvec1() {
    use smallvec1::{smallvec, SmallVec};

    test!(SmallVec<[usize; 2]>)
        .assert_identical::<Vec<usize>>()
        .assert_allows_ser_roundtrip([smallvec![], smallvec![1, 2, 3, 4, 5]])
        .assert_matches_de_roundtrip(arbitrary_values());
}

#[cfg(feature = "smallvec2")]
#[test]
fn smallvec2() {
    use smallvec2::{SmallVec};

    test!(SmallVec<usize, 2>)
        .assert_identical::<Vec<usize>>()
        .assert_allows_ser_roundtrip([SmallVec::new(), SmallVec::from(&[1, 2, 3, 4, 5])])
        .assert_matches_de_roundtrip(arbitrary_values());
}