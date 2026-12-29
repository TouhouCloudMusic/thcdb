#[test]
fn test_pascal_case() {
    assert_eq!(super::pascal_case("hello"), "Hello");
    assert_eq!(super::pascal_case("foo_bar"), "FooBar");
    assert_eq!(super::pascal_case("a"), "A");
    assert_eq!(super::pascal_case("A"), "A");
}

#[test]
fn test_get_field_and_variant_names() {
    let ident = syn::parse_quote!(foo_bar);
    let (field_name, variant_name) = super::field_names(&ident, None);
    assert_eq!(field_name, "foo_bar");
    assert_eq!(variant_name.to_string(), "FooBar");

    let (field_name, variant_name) = super::field_names(&ident, Some("baz"));
    assert_eq!(field_name, "baz");
    assert_eq!(variant_name.to_string(), "Baz");
}
