use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DataStruct, DeriveInput, Fields, Ident};

pub(super) fn derive_impl(input: &DeriveInput) -> syn::Result<TokenStream> {
    let Data::Struct(DataStruct {
        fields: Fields::Named(fields),
        ..
    }) = &input.data
    else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Getters requires a struct with named fields",
        ));
    };

    let mut methods = TokenStream::new();
    for field in &fields.named {
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("getter")) {
            let mode = attr.parse_args::<Ident>()?;
            let name = &field.ident;
            let ty = &field.ty;
            methods.extend(match mode.to_string().as_str() {
                "copy" => quote! {
                    pub const fn #name(&self) -> #ty {
                        self.#name
                    }
                },
                "borrow" => quote! {
                    pub const fn #name(&self) -> &#ty {
                        &self.#name
                    }
                },
                "deref" => quote! {
                    pub fn #name(&self) -> &<#ty as ::core::ops::Deref>::Target {
                        &self.#name
                    }
                },
                _ => return Err(syn::Error::new_spanned(
                    mode,
                    "expected copy, borrow, or deref",
                )),
            });
        }
    }

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            #methods
        }
    })
}
