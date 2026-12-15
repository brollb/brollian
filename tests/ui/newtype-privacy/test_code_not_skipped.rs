// A project that wants its test doubles held to the same rule turns the skip off.
#[cfg(test)]
mod tests {
    pub struct MockThing(pub String); //~ newtype-privacy
}
