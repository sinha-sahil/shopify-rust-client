use shopify_client::common::gid::Gid;

#[test]
fn should_keep_the_key_when_it_reads_a_cart_token() {
    assert_eq!(
        Gid::cart_token_of("gid://shopify/Cart/tok123?key=k1"),
        "tok123?key=k1"
    );
}

#[test]
fn should_return_the_value_when_it_is_already_a_cart_token() {
    assert_eq!(Gid::cart_token_of("tok123?key=k1"), "tok123?key=k1");
}

#[test]
fn should_leave_a_non_cart_gid_untouched_when_it_reads_a_cart_token() {
    assert_eq!(
        Gid::cart_token_of("gid://shopify/Order/1"),
        "gid://shopify/Order/1"
    );
}
