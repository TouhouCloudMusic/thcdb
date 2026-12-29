use darling::FromDeriveInput;
use proc_macro2::{TokenStream, TokenTree};
use quote::{format_ident, quote};
use syn::{Attribute, DeriveInput};

use crate::field_name::field_names;
use crate::merge::Metadata;

fn overrides_value_type(attr: &Attribute) -> bool {
    let Ok(list) = attr.meta.require_list() else {
        return false;
    };
    let tokens: Vec<_> = list.tokens.clone().into_iter().collect();
    tokens
        .split(
            |token| matches!(token, TokenTree::Punct(p) if p.as_char() == ','),
        )
        .any(|option| {
            matches!(option, [TokenTree::Ident(key), TokenTree::Punct(eq), ..]
                if key == "value_type" && eq.as_char() == '=')
        })
}

pub fn derive_impl(input: &DeriveInput) -> syn::Result<TokenStream> {
    let metadata = Metadata::from_derive_input(input)?;
    let edit = &input.ident;
    let vis = &input.vis;
    let edit_field = metadata.edit_field();
    let merged = format_ident!("Merged{}", metadata.base_name);
    let mut variants = Vec::new();
    let mut fields = Vec::new();
    let mut assignments = Vec::new();

    for field in metadata.fields() {
        let ident =
            field.ident.as_ref().expect("named fields have identifiers");
        let (name, variant) = field_names(ident, None);
        let vis = &field.vis;
        let ty = &field.ty;
        let schema_attrs = field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("schema"));
        // The outer Option only controls omission of unresolved fields.
        let default_type = if schema_attrs.clone().any(overrides_value_type) {
            None
        } else {
            Some(quote! { #[schema(value_type = #ty)] })
        };

        variants.push(quote! {
            #[serde(rename = #name)]
            #variant,
        });
        fields.push(quote! {
            #[serde(rename = #name, skip_serializing_if = "Option::is_none")]
            #default_type
            #(#schema_attrs)*
            #vis #ident: Option<#ty>,
        });
        assignments.push(quote! {
            #ident: if unresolved(&#edit_field::#variant) {
                None
            } else {
                Some(self.#ident)
            },
        });
    }

    Ok(quote! {
        #[derive(Debug, PartialEq, Eq, ::serde::Serialize, ::utoipa::ToSchema)]
        #vis enum #edit_field {
            #(#variants)*
        }

        #[derive(::serde::Serialize, ::utoipa::ToSchema)]
        #vis struct #merged {
            #(#fields)*
        }

        impl #edit {
            pub fn into_merged(self, unresolved: impl Fn(&#edit_field) -> bool) -> #merged {
                #merged {
                    #(#assignments)*
                }
            }
        }
    })
}
