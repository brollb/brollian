fn resolve(code: &Code) -> u8 {
    match code {
        Code::Ok => 0,
        Code::Retry => 1,
        _ => {
            record_unknown(code);
            panic!("unhandled code");
        }
    }
}
