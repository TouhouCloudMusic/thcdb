#![expect(
    clippy::needless_continue,
    clippy::option_if_let_else,
    reason = "emitted by darling's derive macro"
)]

use from_ref_arc::derive_from_ref_arc_impl;
use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

mod auto_mapper;
mod cmp_chain;
mod field_name;
mod from_ref_arc;
mod getters;
mod merge;
mod merge_snapshot;
mod merged_fields;
mod observe;
mod utils;

/// Traces a database operation and attaches its name to database errors.
///
/// Place `#[infra_db::observe("tag.find_by_id")]` on an async function to
/// run its body through `::infra_db::observe`. The body must produce a
/// `Result<T, DatabaseFailure>`.
///
/// A synchronous function's body must be a single direct function call
/// such as `load_tag(id)`. Method calls such as `repo.load_tag(id)` are
/// unsupported. The call runs immediately, before the returned future is
/// polled. Errors from that future must convert into `DatabaseFailure`.
///
/// In both forms, the error type exposed to callers must implement
/// `From<DatabaseError>`.
///
/// Use `crate = path` to select the module that provides `observe`. Inside
/// `infra_db`, write `#[crate::observe("tag.find_by_id", crate = crate)]`.
#[proc_macro_attribute]
pub fn observe(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as observe::Args);
    let function = parse_macro_input!(input as syn::ItemFn);
    match observe::expand(&args, function) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

#[proc_macro_derive(FromRefArc, attributes(from_ref_arc))]
pub fn derive_from_ref_arc(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match derive_from_ref_arc_impl(&input) {
        Ok(v) => v.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// Generates a public enum with one variant per named struct field.
///
/// For a struct named `Row`, the enum defaults to `RowFieldName`. Each
/// variant uses the field name in `PascalCase`. Its `as_str()`, `Display`,
/// and `AsRef<str>` implementations use the original spelling without `r#`.
///
/// # Examples
///
/// Use `name` and `derive` to customize the enum. On a field, `rename`
/// changes both the variant name and its string value, and `skip` omits
/// the variant.
///
/// ```
/// use proc_macros::FieldName;
///
/// #[derive(FieldName)]
/// #[field_name(name = Column, derive(Debug, PartialEq))]
/// struct Row {
///     end_date: String,
///     #[field_name(rename = "release_type")]
///     r#type: String,
///     #[field_name(skip)]
///     internal_id: i32,
/// }
///
/// assert_eq!(Column::EndDate.as_str(), "end_date");
/// assert_eq!(Column::ReleaseType.to_string(), "release_type");
/// ```
#[proc_macro_derive(FieldName, attributes(field_name))]
pub fn derive_field_name(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match field_name::derive_impl(&input) {
        Ok(v) => v.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// Generates an enum identifying edit fields and a struct that serializes
/// only the resolved fields.
///
/// Apply `#[derive(MergedFields)]` and `#[merge(base_name = Artist)]`
/// to a struct with named fields. The derive generates an `ArtistEditField`
/// variant for each field and an `into_merged` method that consumes the edit
/// and returns a `MergedArtist`. Both generated types derive `serde::Serialize`
/// and `utoipa::ToSchema`.
///
/// `edit.into_merged(unresolved)` calls `unresolved` with a reference to each
/// field's variant. Each field of type `T` becomes an `Option<T>`. If the
/// predicate returns `true`, the field is `None` and serialization omits it.
/// Otherwise, the field is `Some(value)`, even when `value` is itself `None`.
///
/// # Examples
///
/// Suppose an artist edit has two fields, `name: String` and
/// `dates: Option<DateRange>`. The name is disputed and the edit clears
/// the date range by setting `dates` to `None`. The result of
/// `edit.into_merged(|field| *field == ArtistEditField::Name)` serializes
/// to JSON with `name` omitted and `dates` set to `null`.
///
/// ```json
/// {"dates": null}
/// ```
///
/// # `OpenAPI` schema
///
/// Merged fields inherit the edit fields' `#[schema(...)]` attributes.
/// By default, each field is optional and retains its original type and
/// nullability. To override the schema type for a custom collection that
/// serializes as an array of strings, use `#[schema(value_type = Vec<String>)]`.
#[proc_macro_derive(MergedFields, attributes(merge, schema))]
pub fn derive_merged_fields(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match merged_fields::derive_impl(&input) {
        Ok(v) => v.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// Generates public getters only for named fields marked with `#[getter(...)]`.
///
/// `#[getter(copy)]` returns the field by value and `#[getter(borrow)]` returns
/// a shared reference. Both generate `const fn` methods. `#[getter(deref)]`
/// borrows the field's `Deref` target, such as `str` for `String` or `[T]`
/// for `Vec<T>`.
#[proc_macro_derive(Getters, attributes(getter))]
pub fn derive_getters(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match getters::derive_impl(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Generates `base.merge(proposed, current)` for a snapshot with named fields.
/// By default, the merge compares each field as a single value.
///
/// Set `#[merge(base_name = Song)]` on the snapshot to report conflicts
/// using the `SongEditField` enum generated by [`MergedFields`]. Each field
/// maps to its `PascalCase` variant.
///
/// Use `#[merge(ordered)]` for an ordered list or
/// `#[merge(ordered_by = |artist| artist.artist_id)]` to identify list items
/// by key. `#[merge(groups_by = |name| name.language_id)]` merges each group
/// independently. `#[merge(with = merge_relations)]` delegates a field of
/// type `T` to a function that takes `ThreeWay<&T>` and returns `Option<T>`.
#[proc_macro_derive(MergeSnapshot, attributes(merge))]
pub fn derive_merge_snapshot(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match merge_snapshot::derive_impl(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

#[proc_macro_derive(AutoMapper, attributes(mapper))]
pub fn derive_auto_mapper(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match auto_mapper::derive_impl(&input) {
        Ok(v) => v.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

#[proc_macro]
pub fn cmp_chain(input: TokenStream) -> TokenStream {
    cmp_chain::cmp_chain(input.into()).into()
}
