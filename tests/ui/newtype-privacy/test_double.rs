// A mock the test module builds by hand.
#[cfg(test)]
mod tests {
    pub struct MockOrgResolver(pub Result<String, OrgResolveError>);
}
