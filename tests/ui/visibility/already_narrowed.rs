// Each of these is the author having already answered the question.
pub(crate) struct StagedBatch {
    pub(crate) key: ObjectKey,
}

pub(super) fn retire(key: &ObjectKey) {}

mod inner {
    pub(in crate::inner) fn helper() {}
}
