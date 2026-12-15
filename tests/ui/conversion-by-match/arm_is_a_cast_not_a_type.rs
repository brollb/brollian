// Counting, not converting. One arm is a cast rather
// than a named type, so the arms do not all build one thing. The sibling arm builds a
// capitalised type, so only the all-arms requirement can reject this.
fn measure(chunks: &[InputChunk]) -> Size {
    chunks
        .iter()
        .map(|chunk| match chunk {
            InputChunk::EncodedText { tokens } => tokens.len() as u64,
            InputChunk::Image { expected_tokens } => Size::Fixed(expected_tokens.get()),
        })
        .sum()
}
