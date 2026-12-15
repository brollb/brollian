// An op *has* an effect, it is not one, so
// `From<Op> for Effect` would be wrong. The bare noun name is what says so.
impl Op {
    fn effect(self) -> Effect {
        match self {
            Self::Forward => Effect::Read,
            Self::OptimStep => Effect::Lineage(LineageWrite::OptimStep),
        }
    }
}
