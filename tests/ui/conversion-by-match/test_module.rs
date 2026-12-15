#[cfg(test)]
mod tests {
    fn to_status(raw: Raw) -> Status {
        match raw {
            Raw::Small => Status::Small,
            Raw::Large => Status::Large,
        }
    }
}
