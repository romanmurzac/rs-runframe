pub fn status() -> &'static str {
    "runframe ready"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_ready() {
        assert_eq!(status(), "runframe ready");
    }
}
