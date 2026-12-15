//! A whole module living in the root.
//! The finding is reported once, at the first item.
use std::time::Duration;

pub struct ExponentialBackoff { //~ crate-root-logic: a root is doc comments and re-exports
    next: Duration,
}

impl ExponentialBackoff {
    pub fn new(initial: Duration) -> Self {
        Self { next: initial }
    }
}

pub enum Next {
    Wait(Duration),
    GiveUp,
}

pub fn retry() {}
