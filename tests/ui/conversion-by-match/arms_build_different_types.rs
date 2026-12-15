fn pick(raw: Raw) -> Outcome {
    some(raw).map_err(|e| match e {
        Raw::Small => Outcome::Small,
        Raw::Large => Other::Large,
    })
}
