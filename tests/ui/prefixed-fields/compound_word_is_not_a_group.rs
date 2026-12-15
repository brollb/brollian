// `forward_backward` is one operation's name,
// not a part of `forward`. A bare field joins a group; it does not make one.
struct OperationSlots {
    forward: Option<Slot>,
    forward_backward: Option<Slot>,
    optim_step: Option<Slot>,
}
