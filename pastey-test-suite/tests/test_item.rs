#![allow(clippy::let_underscore_untyped)]

mod test_basic {
    use pastey::paste;

    struct Struct;

    paste! {
        impl Struct {
            fn [<a b c>]() {}
        }
    }

    #[test]
    fn test() {
        Struct::abc();
    }
}

mod test_in_impl {
    use pastey::paste;

    struct Struct;

    impl Struct {
        paste! {
            fn [<a b c>]() {}
        }
    }

    #[test]
    fn test() {
        Struct::abc();
    }
}

mod test_none_delimited_single_ident {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                fn f() -> &'static str {
                    stringify!($id)
                }
            }
        };
    }

    m!(i32x4);

    #[test]
    fn test() {
        assert_eq!(f(), "i32x4");
    }
}

mod test_none_delimited_single_lifetime {
    use pastey::paste;

    macro_rules! m {
        ($life:lifetime) => {
            paste! {
                pub struct S<$life>(#[allow(dead_code)] pub &$life ());
                impl<$life> S<$life> {
                    fn f() {}
                }
            }
        };
    }

    m!('a);

    #[test]
    fn test() {
        S::f();
    }
}

mod test_to_lower {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                fn [<my_ $id:lower _here>](_arg: u8) -> &'static str {
                    stringify!([<$id:lower>])
                }
            }
        };
    }

    m!(Test);

    #[test]
    fn test_to_lower() {
        assert_eq!(my_test_here(0), "test");
    }
}

mod test_to_upper {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                const [<MY_ $id:upper _HERE>]: &str = stringify!([<$id:upper>]);
            }
        };
    }

    m!(Test);

    #[test]
    fn test_to_upper() {
        assert_eq!(MY_TEST_HERE, "TEST");
    }
}

mod test_to_snake {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                const DEFAULT_SNAKE: &str = stringify!([<$id:snake>]);
                const LOWER_SNAKE: &str = stringify!([<$id:snake:lower>]);
                const UPPER_SNAKE: &str = stringify!([<$id:snake:upper>]);
            }
        };
    }

    m!(ThisIsButATest);

    #[test]
    fn test_to_snake() {
        assert_eq!(DEFAULT_SNAKE, "this_is_but_a_test");
        assert_eq!(LOWER_SNAKE, "this_is_but_a_test");
        assert_eq!(UPPER_SNAKE, "THIS_IS_BUT_A_TEST");
    }
}

mod test_to_snake_number {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                const DEFAULT_SNAKE_NUMBER: &str = stringify!([<$id:snake_number>]);
                const LOWER_SNAKE_NUMBER: &str = stringify!([<$id:snake_number:lower>]);
                const UPPER_SNAKE_NUMBER: &str = stringify!([<$id:snake_number:upper>]);
            }
        };
    }

    m!(ThisIsButA1Test);

    #[test]
    fn test_to_snake_number() {
        assert_eq!(DEFAULT_SNAKE_NUMBER, "this_is_but_a_1_test");
        assert_eq!(LOWER_SNAKE_NUMBER, "this_is_but_a_1_test");
        assert_eq!(UPPER_SNAKE_NUMBER, "THIS_IS_BUT_A_1_TEST");
    }
}

mod test_to_camel {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                const DEFAULT_CAMEL: &str = stringify!([<$id:camel>]);
                const LOWER_CAMEL: &str = stringify!([<$id:camel:lower>]);
                const UPPER_CAMEL: &str = stringify!([<$id:camel:upper>]);
            }
        };
    }

    m!(this_is_but_a_test);

    #[test]
    fn test_to_camel() {
        assert_eq!(DEFAULT_CAMEL, "ThisIsButATest");
        assert_eq!(LOWER_CAMEL, "thisisbutatest");
        assert_eq!(UPPER_CAMEL, "THISISBUTATEST");
    }
}

mod test_to_lower_camel {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                const DEFAULT_LOWER_CAMEL: &str = stringify!([<$id:lower_camel>]);
            }
        };
    }

    m!(this_is_but_a_test);

    #[test]
    fn test_to_lower_camel() {
        assert_eq!(DEFAULT_LOWER_CAMEL, "thisIsButATest");
    }
}

mod test_to_camel_edge {
    use pastey::paste;

    macro_rules! m {
        ($id:ident) => {
            paste! {
                const DEFAULT_CAMEL_EDGE: &str = stringify!([<$id:camel_edge>]);
                const LOWER_CAMEL_EDGE: &str = stringify!([<$id:camel_edge:lower>]);
                const UPPER_CAMEL_EDGE: &str = stringify!([<$id:camel_edge:upper>]);
            }
        };
    }

    m!(__this_is_but_a__test);

    #[test]
    fn test_to_camel_edge() {
        assert_eq!(DEFAULT_CAMEL_EDGE, "__ThisIsButA_Test");
        assert_eq!(LOWER_CAMEL_EDGE, "__thisisbuta_test");
        assert_eq!(UPPER_CAMEL_EDGE, "__THISISBUTA_TEST");
    }
}

mod test_doc_expr {
    // https://github.com/dtolnay/paste/issues/29

    use pastey::paste;

    macro_rules! doc_expr {
        ($doc:expr) => {
            paste! {
                #[doc = $doc]
                pub struct S;
            }
        };
    }

    doc_expr!(stringify!(...));

    #[test]
    fn test_doc_expr() {
        let _: S;
    }
}

mod test_type_in_path {
    // https://github.com/dtolnay/paste/issues/31

    use pastey::paste;

    mod keys {
        #[derive(Default)]
        pub struct Mib<T = ()>(std::marker::PhantomData<T>);
    }

    macro_rules! types {
        ($mib:ty) => {
            paste! {
                #[derive(Default)]
                pub struct S(pub keys::$mib);
            }
        };
    }

    macro_rules! write {
        ($fn:ident, $field:ty) => {
            paste! {
                pub fn $fn() -> $field {
                    $field::default()
                }
            }
        };
    }

    types! {Mib<[usize; 2]>}
    write! {get_a, keys::Mib}
    write! {get_b, usize}

    #[test]
    fn test_type_in_path() {
        let _: S;
        let _ = get_a;
        let _ = get_b;
    }
}

mod test_type_in_fn_arg {
    // https://github.com/dtolnay/paste/issues/38

    use pastey::paste;

    fn jit_address(_node: ()) {}

    macro_rules! jit_reexport {
        ($fn:ident, $arg:ident : $typ:ty) => {
            paste! {
                pub fn $fn($arg: $typ) {
                    [<jit_ $fn>]($arg);
                }
            }
        };
    }

    jit_reexport!(address, node: ());

    #[test]
    fn test_type_in_fn_arg() {
        let _ = address;
    }
}

mod test_pat_in_expr_position {
    // https://github.com/xiph/rav1e/pull/2324/files

    use pastey::paste;

    macro_rules! rav1e_bad {
        ($e:pat) => {
            paste! {
                #[test]
                fn test() {
                    let _ = $e;
                }
            }
        };
    }

    rav1e_bad!(std::fmt::Error);
}

mod test_raw_mode {
    use pastey::paste;

    macro_rules! m{
        ($name:ident $(- $name_tail:ident)*) => {
            paste!{
                struct [< $name:camel $( $name_tail)* >];

                impl [< $name:camel $( $name_tail)* >] {
                    fn [< # $name:snake $( _ $name_tail:snake)* >]() {}
                }

            }
        }
    }

    m!(loop);
    m!(loop - xyz);
    m!(dyn);
    m!(unsafe);

    #[test]
    fn test_fn() {
        let _ = Loop::r#loop();
        let _ = Loopxyz::loop_xyz();
        let _ = Dyn::r#dyn();
        let _ = Unsafe::r#unsafe();
    }
}

mod test_join {
    use pastey::paste;

    macro_rules! m {
        ($name:ident, $func:ident) => {
            paste! {
                struct [< # $name:camel >];

                impl [< # $name:camel >] {
                    fn [< $func:snake >](&self) {}

                    fn test()  {
                        [< # $name:camel >].[< $func:snake >]()
                    }
                }
            }
        };
    }

    m!(loop, welcome);

    #[test]
    fn test_fn() {
        Loop::test();
    }
}

mod test_replace_string_literal {
    use pastey::paste;

    macro_rules! m {
        ($($command:ident),+) => {
            paste! {
                $(
                    pub struct $command {}
                )*

                pub enum Command {
                    $(
                        [< $command:replace("Command", "") >] ( $command )
                    ),*
                }
            }
        };
    }

    m! {
        CommandFoo,
        CommandBar
    }

    #[test]
    fn test_replace() {
        let _ = Command::Bar(CommandBar {});
        let _ = Command::Foo(CommandFoo {});
    }
}

mod test_replace {
    use pastey::paste;

    macro_rules! m {
        ($($command:ident, $prefix:tt),+) => {
            paste! {
                $(
                    pub struct $command {}
                )*

                pub enum Command {
                    $(
                        [< $command:replace($prefix, "") >] ( $command )
                    ),*
                }
            }
        };
    }

    m! {
        CommandFoo, Command,
        CommandBar, Command,
        HelloWorld, Hello,
        Hello1234, 1234
    }

    #[test]
    fn test_replace() {
        let _ = Command::Bar(CommandBar {});
        let _ = Command::Foo(CommandFoo {});
        let _ = Command::World(HelloWorld {});
        let _ = Command::Hello(Hello1234 {});
    }
}

mod test_item_macro {
    use pastey::item;

    item! {
        struct [< TestItemMacro >] {
            value: u32,
        }
    }

    #[test]
    fn test_item_macro_coverage() {
        let obj = TestItemMacro { value: 42 };
        assert_eq!(obj.value, 42);
    }
}

#[allow(non_snake_case)]
mod test_replace_none_delimited_expr_arg {
    use pastey::paste;

    macro_rules! replace_with_expr_metavar {
        ($name:ident, $from:expr, $to:expr) => {
            paste! {
                fn [< $name:replace($from, $to) >]() {}
            }
        };
    }
    replace_with_expr_metavar!(HelloWorld, "Hello", "Hi");

    #[test]
    fn test() {
        HiWorld();
    }
}

#[test]
fn test_replace_char_literal_arg() {
    pastey::paste! {
        struct [<Foo:replace('o', 'a')>];
    }
    let _ = Faa;

    pastey::paste! {
        #[allow(non_camel_case_types)]
        struct [<hello_world:replace("_world", 'X')>];
    }
    let _ = helloX;
}

mod test_none_group_before_double_colon_in_attr {
    use pastey::paste;

    macro_rules! allow_lint_group {
        ($lint_group:ident) => {
            paste! {
                #[allow($lint_group::pedantic)]
                pub struct S;
            }
        };
    }

    allow_lint_group!(clippy);

    #[test]
    fn test() {
        let _: S;
    }
}

mod test_none_group_complex_type_before_double_colon {
    use pastey::paste;

    macro_rules! m {
        ($t:ty) => {
            paste! {
                pub const NONE_GROUP_TY_STR: &str = stringify!($t::method);
            }
        };
    }

    m!(Vec<u8>);

    #[test]
    fn test() {
        assert!(!NONE_GROUP_TY_STR.is_empty());
    }
}

mod test_non_colon_punct_in_single_interpolation_group {
    use pastey::paste;

    macro_rules! m {
        ($e:expr) => {
            paste! {
                pub const EXPR_STR: &str = stringify!($e);
            }
        };
    }
    m!(a + b);

    #[test]
    fn test() {
        assert_eq!(EXPR_STR, "a + b");
    }
}

mod test_none_group_before_non_colon_puncts {
    use pastey::paste;

    macro_rules! m {
        ($t:ty) => {
            paste! {
                pub const PUNCT_STR: &str = stringify!($t && true);
            }
        };
    }
    m!(Vec<u8>);

    #[test]
    fn test() {
        assert!(!PUNCT_STR.is_empty());
    }
}

mod test_replace_with_numeric_to_arg {
    use pastey::paste;

    paste! {
        pub struct [<Foo:replace("oo", 42)>];
    }

    #[test]
    fn test() {
        let _ = F42;
    }
}

mod test_item_lifetime_paste {
    use pastey::item;

    item! {
        pub struct LifetimeRef<[<'a>]>(#[allow(dead_code)] pub &[<'a>] ());
    }

    #[test]
    fn test_lifetime_via_item() {
        let _: LifetimeRef<'_>;
    }
}

mod test_item_raw_mode_paste {
    use pastey::item;

    macro_rules! raw_ident_via_item {
        ($kw:ident) => {
            item! {
                #[allow(non_camel_case_types)]
                pub struct [<# $kw Via Item>];
            }
        };
    }
    raw_ident_via_item!(loop);

    #[test]
    fn test_raw_ident_via_item() {
        let _ = loopViaItem;
    }
}

mod test_item_char_unicode_paste {
    use pastey::item;

    item! {
        pub struct [<Char '\u{55}' nit>];
    }

    #[test]
    fn test_char_unicode_via_item() {
        let _ = CharUnit;
    }
}

mod test_item_raw_str_paste {
    use pastey::item;

    item! {
        pub struct [<Raw r"hello" Str>];
    }

    #[test]
    fn test_raw_str_via_item() {
        let _ = RawhelloStr;
    }
}

// A lone `_` arrives as a `TokenTree::Ident`, never a `TokenTree::Punct`, so
// `segment::parse` has no `'_'` punct arm. These cases fail loudly if that ever
// stops being true for some supported rustc version.
mod test_underscore_segment {
    use pastey::{item, paste};

    item! {
        #[allow(non_camel_case_types)]
        pub struct [<Under _ Score>];
    }

    paste! {
        fn [<foo _ bar>]() -> u32 { 7 }
        fn [<_ leading>]() -> u32 { 8 }
        fn [<trailing _>]() -> u32 { 9 }
    }

    #[test]
    fn test_underscore_via_item() {
        let _ = Under_Score;
    }

    #[test]
    fn test_underscore_between_idents() {
        assert_eq!(foo_bar(), 7);
        assert_eq!(_leading(), 8);
        assert_eq!(trailing_(), 9);
    }
}
