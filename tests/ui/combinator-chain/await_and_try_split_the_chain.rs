// `?` and `.await` are stages the reader already sees, and each one splits the
// chain: neither side of either reaches the threshold.
async fn first_label(rows: &[Row], client: &Client) -> Option<String> {
    let id = rows.iter().find(|r| r.valid)?.id();
    let raw = client.get(id).await.name().trim().to_string();
    Some(raw)
}
