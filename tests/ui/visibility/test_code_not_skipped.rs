// A project that wants its test support held to the same question turns the skip off.
#[cfg(test)]
mod tests {
    pub struct Harness { //~ visibility: `Harness`
        pub server: ServerHandle, //~ visibility: `Harness::server`
    }
}
