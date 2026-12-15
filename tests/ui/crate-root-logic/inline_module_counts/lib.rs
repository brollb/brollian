//! `mod foo;` is the map; `mod foo { .. }` written out in the root is the territory.
pub mod declared;

mod inline {
    pub struct Thing; //~ crate-root-logic

    impl Thing {
        pub fn new() -> Self {
            Self
        }
    }

    pub fn one() {}

    pub fn two() {}
}
