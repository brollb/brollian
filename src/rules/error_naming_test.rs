//! The word splitter is a pure function and the whole shape check rests on it, so it is
//! tested here. The rule's behaviour lives in `tests/ui/error-naming/`.

use super::split_camel;

fn words(name: &str) -> Vec<String> {
    split_camel(name)
}

#[test]
fn plain_camel_case() {
    assert_eq!(words("RegionCreateError"), ["Region", "Create", "Error"]);
}

#[test]
fn two_words() {
    assert_eq!(words("UploadError"), ["Upload", "Error"]);
}

#[test]
fn one_word() {
    assert_eq!(words("Error"), ["Error"]);
}

#[test]
fn an_acronym_stays_one_word() {
    // Otherwise `ParseS3EndpointError` would inflate past any threshold.
    assert_eq!(
        words("ParseS3EndpointError"),
        ["Parse", "S3", "Endpoint", "Error"]
    );
}

#[test]
fn a_leading_acronym_stays_one_word() {
    assert_eq!(words("HTTPTimeoutError"), ["HTTP", "Timeout", "Error"]);
}

#[test]
fn digits_belong_to_the_word_they_follow() {
    assert_eq!(words("S3Error"), ["S3", "Error"]);
}

#[test]
fn empty_is_empty() {
    assert!(words("").is_empty());
}
