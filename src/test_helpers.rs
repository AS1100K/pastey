// These functions test `expand_attr`, `expand`, `parse_bracket_as_segments` and
// `pasted_to_tokens`, which cannot be driven through the public API because the
// public macros pre-validate most error cases before reaching them. Plain unit
// tests cannot be used either, since the `proc_macro` crate is unavailable
// outside a proc macro execution context — hence the `paste_test!` macro, which
// runs these during expansion of a `compile_fail` doctest.
//
// Coverage is disabled on them because they are test code, not production code.
// Every case asserts on the outcome: a changed error message or a path that
// stops erroring fails the build rather than silently still counting as covered.

use crate::attr::expand_attr;
use crate::error::Result;
use core::str::FromStr;
use proc_macro::{Delimiter, Group, Ident, Punct, Spacing, Span, TokenStream, TokenTree};

use super::{expand, parse_bracket_as_segments, pasted_to_tokens};

#[cfg_attr(coverage_nightly, coverage(off))]
pub(super) fn expect_err<T>(case: &str, result: Result<T>, expected: &str) {
    match result {
        Ok(_) => panic!("case `{}`: expected error {:?}, got Ok", case, expected),
        Err(error) => assert!(
            error.msg() == expected,
            "case `{}`: expected error {:?}, got {:?}",
            case,
            expected,
            error.msg(),
        ),
    }
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub(super) fn expect_ok<T>(case: &str, result: Result<T>) {
    if let Err(error) = result {
        panic!("case `{}`: expected Ok, got error {:?}", case, error.msg());
    }
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub(super) fn expand_attr_test(scope: Span) {
    // `#[doc = <empty none-delimited group>]`: the group is flattened away and
    // the attribute passes through untouched.
    {
        let mut attr_ts = TokenStream::new();
        attr_ts.extend([
            TokenTree::Ident(Ident::new("doc", scope)),
            TokenTree::Punct(Punct::new('=', Spacing::Alone)),
            TokenTree::Group(Group::new(Delimiter::None, TokenStream::new())),
        ]);
        let mut flag = false;
        expect_ok(
            "doc = empty none-group",
            expand_attr(attr_ts, scope, &mut flag),
        );
    }

    // Two apostrophes inside a doc attribute: the second one hits the
    // already-a-lifetime branch of `segment::paste`.
    {
        let mut attr_ts = TokenStream::new();
        attr_ts.extend([
            TokenTree::Ident(Ident::new("doc", scope)),
            TokenTree::Punct(Punct::new('=', Spacing::Alone)),
            TokenTree::Punct(Punct::new('\'', Spacing::Joint)),
            TokenTree::Punct(Punct::new('\'', Spacing::Alone)),
        ]);
        expect_err(
            "doc = two apostrophes",
            expand_attr(attr_ts, scope, &mut false),
            "unexpected lifetime",
        );
    }

    // Error inside a parenthesized attribute argument list: `allow(...)`.
    {
        let mut attr_ts = TokenStream::new();
        attr_ts.extend([
            TokenTree::Ident(Ident::new("allow", scope)),
            TokenTree::Group(Group::new(
                Delimiter::Parenthesis,
                TokenStream::from_str("doc = : \"world\"").unwrap(),
            )),
        ]);
        expect_err(
            "allow(doc = : \"world\")",
            expand_attr(attr_ts, scope, &mut false),
            "expected identifier after `:`",
        );
    }

    // Same, but nested in `cfg_attr(..)` with a trailing attribute after the
    // comma, so the error is raised mid-list.
    {
        let mut paren_ts = TokenStream::from_str("doc = : \"world\"").unwrap();
        paren_ts.extend([
            TokenTree::Punct(Punct::new(',', Spacing::Alone)),
            TokenTree::Ident(Ident::new("allow", scope)),
        ]);
        let mut attr_ts = TokenStream::new();
        attr_ts.extend([
            TokenTree::Ident(Ident::new("cfg_attr", scope)),
            TokenTree::Group(Group::new(Delimiter::Parenthesis, paren_ts)),
        ]);
        expect_err(
            "cfg_attr(doc = : \"world\", allow)",
            expand_attr(attr_ts, scope, &mut false),
            "expected identifier after `:`",
        );
    }

    // Attribute error surfaced through `expand` rather than `expand_attr`.
    {
        let mut contains = false;
        expect_err(
            "expand over #[doc = : \"world\"]",
            expand(
                TokenStream::from_str("# [ doc = : \"world\" ] fn f () { }").unwrap(),
                &mut contains,
                true,
            ),
            "expected identifier after `:`",
        );
    }

    // Top-level none-delimited group followed by `:` and `@`: not a paste
    // operation, so it is passed through rather than parsed.
    {
        let mut ts = TokenStream::new();
        ts.extend([
            TokenTree::Group(Group::new(
                Delimiter::None,
                TokenStream::from_str("x").unwrap(),
            )),
            TokenTree::Punct(Punct::new(':', Spacing::Alone)),
            TokenTree::Punct(Punct::new('@', Spacing::Alone)),
        ]);
        expect_ok("none-group then `: @`", expand(ts, &mut false, false));
    }

    // Paste bracket nested inside a parenthesized group: recursion into
    // `expand` for a delimited group, with an invalid `+` segment inside.
    {
        let mut inner_bracket = TokenStream::new();
        inner_bracket.extend([
            TokenTree::Punct(Punct::new('<', Spacing::Alone)),
            TokenTree::Ident(Ident::new("foo", scope)),
            TokenTree::Punct(Punct::new('+', Spacing::Alone)),
            TokenTree::Ident(Ident::new("bar", scope)),
            TokenTree::Punct(Punct::new('>', Spacing::Alone)),
        ]);
        let bracket = TokenTree::Group(Group::new(Delimiter::Bracket, inner_bracket));
        let mut paren_inner = TokenStream::new();
        paren_inner.extend([bracket]);
        let paren_ts = TokenStream::from(TokenTree::Group(Group::new(
            Delimiter::Parenthesis,
            paren_inner,
        )));
        expect_err(
            "( [< foo + bar >] )",
            expand(paren_ts, &mut false, false),
            "unexpected punct",
        );
    }

    // Single-interpolation flattening: none-group whose contents end in `:`,
    // `: @` and `: :` respectively. All three are passed through unchanged.
    {
        let mut inner = TokenStream::new();
        inner.extend([
            TokenTree::Ident(Ident::new("x", scope)),
            TokenTree::Punct(Punct::new(':', Spacing::Alone)),
        ]);
        let mut ts = TokenStream::new();
        ts.extend([TokenTree::Group(Group::new(Delimiter::None, inner))]);
        expect_ok("flatten none-group `x :`", expand(ts, &mut false, true));
    }

    {
        let mut inner = TokenStream::new();
        inner.extend([
            TokenTree::Ident(Ident::new("x", scope)),
            TokenTree::Punct(Punct::new(':', Spacing::Joint)),
            TokenTree::Punct(Punct::new('@', Spacing::Alone)),
        ]);
        let mut ts = TokenStream::new();
        ts.extend([TokenTree::Group(Group::new(Delimiter::None, inner))]);
        expect_ok("flatten none-group `x : @`", expand(ts, &mut false, true));
    }

    {
        let mut inner = TokenStream::new();
        inner.extend([
            TokenTree::Ident(Ident::new("x", scope)),
            TokenTree::Punct(Punct::new(':', Spacing::Joint)),
            TokenTree::Punct(Punct::new(':', Spacing::Joint)),
        ]);
        let mut ts = TokenStream::new();
        ts.extend([TokenTree::Group(Group::new(Delimiter::None, inner))]);
        expect_ok("flatten none-group `x : :`", expand(ts, &mut false, true));
    }
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub(super) fn parse_bracket_as_segments_test(scope: Span) {
    // Missing opening `<`.
    expect_err(
        "foo >",
        parse_bracket_as_segments(TokenStream::from_str("foo >").unwrap(), scope),
        "expected `<`",
    );
    // Empty input: nothing to read at all.
    expect_err(
        "empty input",
        parse_bracket_as_segments(TokenStream::new(), scope),
        "expected `[< ... >]`",
    );
    // Missing closing `>` — the `None` arm after `segment::parse`.
    expect_err(
        "< foo",
        parse_bracket_as_segments(TokenStream::from_str("< foo").unwrap(), scope),
        "expected `[< ... >]`",
    );
    // Trailing token after the closing `>`.
    expect_err(
        "< foo > extra",
        parse_bracket_as_segments(TokenStream::from_str("< foo > extra").unwrap(), scope),
        "unexpected input, expected `[< ... >]`",
    );
    // Unsupported punct as a segment.
    expect_err(
        "< foo +",
        parse_bracket_as_segments(TokenStream::from_str("< foo +").unwrap(), scope),
        "unexpected punct",
    );
    // `0invalid` lexes as an integer literal with an `invalid` suffix, so this
    // is accepted. Kept to document that suffixed literals are not rejected.
    expect_ok(
        "pasted_to_tokens(0invalid)",
        pasted_to_tokens(String::from("0invalid"), scope),
    );
    // `0 ` does not lex as a single token: the `LexError` path.
    expect_err(
        "pasted_to_tokens(`0 `)",
        pasted_to_tokens(String::from("0 "), scope),
        "`\"0 \"` is not a valid literal",
    );
    // `env!` with no argument list.
    expect_err(
        "< env !",
        parse_bracket_as_segments(TokenStream::from_str("< env !").unwrap(), scope),
        "expected `(` after `env!`",
    );

    // Nested none-delimited group containing an unsupported punct: the
    // recursive `segment::parse` call reports it.
    {
        let mut inner_ts = TokenStream::new();
        inner_ts.extend([TokenTree::Punct(Punct::new('@', Spacing::Alone))]);
        let mut ts = TokenStream::new();
        ts.extend([
            TokenTree::Punct(Punct::new('<', Spacing::Alone)),
            TokenTree::Group(Group::new(Delimiter::None, inner_ts)),
            TokenTree::Punct(Punct::new('>', Spacing::Alone)),
        ]);
        expect_err(
            "< <@> >",
            parse_bracket_as_segments(ts, scope),
            "unexpected punct",
        );
    }

    // Leading punct that is not `<`.
    {
        let mut ts = TokenStream::new();
        ts.extend([
            TokenTree::Punct(Punct::new('*', Spacing::Alone)),
            TokenTree::Ident(Ident::new("foo", scope)),
            TokenTree::Punct(Punct::new('>', Spacing::Alone)),
        ]);
        expect_err(
            "* foo >",
            parse_bracket_as_segments(ts, scope),
            "expected `<`",
        );
    }
}
