use runframe::status;

#[test]
fn status_is_ready() {
    assert_eq!(status(), "runframe ready");
}
