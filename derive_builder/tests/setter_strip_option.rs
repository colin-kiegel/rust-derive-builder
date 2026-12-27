#[macro_use]
extern crate derive_builder;

#[derive(Debug, PartialEq, Default, Builder, Clone)]
struct Lorem {
    #[builder(setter(into))]
    full_opt: Option<String>,
    #[builder(setter(into, strip_option))]
    strip_opt: Option<String>,
    #[builder(setter(strip_option))]
    strip_opt_i32: Option<i32>,
    #[builder(setter(strip_option))]
    strip_opt_vec: Option<Vec<i32>>,
}

#[derive(Debug, PartialEq, Default, Builder, Clone)]
#[builder(setter(into, strip_option))]
struct Ipsum {
    foo: u32,
    strip_opt: Option<String>,
    #[builder(default)]
    strip_opt_with_default: Option<String>,
}

#[test]
fn generic_field() {
    let x = LoremBuilder::default()
        .full_opt(Some("foo".to_string()))
        .strip_opt("bar")
        .strip_opt_i32(32)
        .strip_opt_vec(vec![33])
        .build()
        .unwrap();

    assert_eq!(
        x,
        Lorem {
            full_opt: Some("foo".to_string()),
            strip_opt: Some("bar".to_string()),
            strip_opt_i32: Some(32),
            strip_opt_vec: Some(vec![33]),
        }
    );
}

#[test]
fn generic_struct() {
    let x = IpsumBuilder::default()
        .foo(42u8)
        .strip_opt("bar")
        .build()
        .unwrap();

    assert_eq!(
        x,
        Ipsum {
            foo: 42u32,
            strip_opt: Some("bar".to_string()),
            strip_opt_with_default: None,
        }
    );
}

#[test]
fn default_option_preserves_required_fields_and_explicit_defaults() {
    #[derive(Builder)]
    #[builder(setter(into, strip_option, default_option))]
    struct Request {
        name: String,
        limit: Option<u8>,
        offset: std::option::Option<u8>,
        #[builder(default = "Some(5)")]
        count: core::option::Option<u8>,
    }

    assert!(RequestBuilder::default().build().is_err());
    let mut builder = RequestBuilder::default();
    let request = builder.name("example").build().unwrap();
    assert_eq!(request.name, "example");
    assert_eq!(request.limit, None);
    assert_eq!(request.offset, None);
    assert_eq!(request.count, Some(5));
    assert_eq!(builder.limit(3u8).build().unwrap().limit, Some(3));
}

#[test]
fn default_option_without_stripping_respects_struct_default() {
    #[derive(Builder)]
    #[builder(setter(default_option), default = "Request { limit: Some(7) }")]
    struct Request {
        limit: Option<u8>,
    }

    let mut builder = RequestBuilder::default();
    assert_eq!(builder.build().unwrap().limit, Some(7));
    assert_eq!(builder.limit(None).build().unwrap().limit, None);
}
