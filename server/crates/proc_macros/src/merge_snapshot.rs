use darling::util::Callable;
use darling::{FromDeriveInput, FromField};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Error, Ident, Path};

use crate::field_name::field_names;
use crate::merge::Metadata;

#[derive(FromField)]
#[darling(attributes(merge))]
struct Field {
    ident: Option<Ident>,
    #[darling(default)]
    ordered: bool,
    ordered_by: Option<Callable>,
    groups_by: Option<Callable>,
    with: Option<Path>,
}

impl Field {
    const fn name(&self) -> &Ident {
        self.ident.as_ref().expect("named fields have identifiers")
    }

    fn strategy(&self) -> syn::Result<Option<TokenStream>> {
        let name = self.name();
        let method =
            match (self.ordered, &self.ordered_by, &self.groups_by, &self.with)
            {
                (false, None, None, None) => return Ok(None),
                (true, None, None, None) => quote! { merge_ordered() },
                (false, Some(key), None, None) => {
                    quote! { merge_ordered_by_key(#key) }
                }
                (false, None, Some(key), None) => quote! {
                    merge_groups_by_key(#key).map(::core::convert::Into::into)
                },
                (false, None, None, Some(merge)) => {
                    return Ok(Some(
                        quote! { #merge(versions.map(|s| &s.#name)) },
                    ));
                }
                _ => {
                    return Err(Error::new_spanned(
                        name,
                        "choose one merge strategy per field",
                    ));
                }
            };
        Ok(Some(
            quote! { versions.map(|s| s.#name.as_slice()).#method },
        ))
    }
}

pub(super) fn derive_impl(input: &DeriveInput) -> syn::Result<TokenStream> {
    let metadata = Metadata::from_derive_input(input)?;
    let ident = &input.ident;
    let edit_field = metadata.edit_field();
    let mut decisions = TokenStream::new();
    let mut assignments = TokenStream::new();
    for field in metadata.fields() {
        let field = Field::from_field(&field)?;
        let name = field.name();
        let decision = format_ident!("__merge_{}", name);
        let (_, variant) = field_names(name, None);
        let conflicts = quote! { [#edit_field::#variant] };
        if let Some(result) = field.strategy()? {
            decisions.extend(quote! {
                let #decision = ctx.group(#conflicts, #result);
            });
            assignments.extend(quote! {
                if let Some(value) = #decision {
                    applied.#name = value;
                }
            });
        } else {
            decisions.extend(quote! {
                let #decision = ctx.should_use_proposed_value(
                    #conflicts,
                    versions.map(|s| &s.#name),
                );
            });
            assignments.extend(quote! {
                if #decision {
                    applied.#name = proposed.#name;
                }
            });
        }
    }

    Ok(quote! {
        impl #ident {
            pub fn merge(
                &self,
                proposed: Self,
                current: Self,
            ) -> ::catalog_model::merge::Merge<Self, #edit_field> {
                ::catalog_model::merge::Merge::run(|ctx| {
                    let versions = ::three_way::ThreeWay::new(self, &proposed, &current);
                    #decisions

                    let mut applied = current;
                    #assignments
                    applied
                })
            }
        }
    })
}
