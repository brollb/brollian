fn widen(raw: Raw) -> Wide {
    some(raw).map(|r| match r { //~ conversion-by-match: builds `Wide`
        Raw::Small => Wide::Small,
        Raw::Large => Wide::Large,
    })
}
