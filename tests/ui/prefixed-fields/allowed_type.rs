// A flat shape that is deliberate — here a CLI whose flags are the interface — is
// named in [prefixed-fields] allow-types.
struct Args {
    verbose: bool,
    minio_endpoint: String,
    minio_bucket: String,
    minio_access_key: String,
}
