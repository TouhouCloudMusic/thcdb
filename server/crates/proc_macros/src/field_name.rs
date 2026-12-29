use darling::util::PathList;
use darling::{FromDeriveInput, FromField};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{DeriveInput, Ident};

#[cfg(test)]
mod test;

#[derive(Debug, FromDeriveInput)]
#[darling(supports(struct_named), attributes(field_name))]
struct Metadata {
    ident: syn::Ident,
    name: Option<Ident>,
    #[darling(default)]
    derive: PathList,
    data: darling::ast::Data<(), FieldAttr>,
}

#[derive(Debug, FromField)]
#[darling(attributes(field_name))]
struct FieldAttr {
    ident: Option<Ident>,
    rename: Option<String>,
    #[darling(default)]
    skip: bool,
}

pub fn derive_impl(input: &DeriveInput) -> syn::Result<TokenStream> {
    let data = Metadata::from_derive_input(input)?;

    Ok(gen_names(&data))
}

fn gen_names(metadata: &Metadata) -> TokenStream {
    let name = &metadata.ident;
    let enum_name = metadata
        .name
        .clone()
        .unwrap_or_else(|| format_ident!("{name}FieldName"));
    let derives = metadata.derive.iter();
    let has_derive = |name: &str| {
        metadata.derive.iter().any(|path| {
            path.segments
                .last()
                .is_some_and(|segment| segment.ident == name)
        })
    };
    let serde = has_derive("Serialize") || has_derive("Deserialize");
    let schema = has_derive("ToSchema");

    let mut variants = Vec::new();
    let mut to_str_match_arms = Vec::new();

    for field in metadata.data.as_ref().take_struct().unwrap().fields {
        if field.skip {
            continue;
        }

        let (field_name, variant_name) = field_names(
            field.ident.as_ref().expect("named fields have identifiers"),
            field.rename.as_deref(),
        );
        let rename = if serde {
            quote! { #[serde(rename = #field_name)] }
        } else if schema {
            quote! { #[schema(rename = #field_name)] }
        } else {
            TokenStream::new()
        };
        variants.push(quote! { #rename #variant_name });
        to_str_match_arms.push(quote! {
            Self::#variant_name => #field_name,
        });
    }

    quote! {
        #[derive(#(#derives),*)]
        pub enum #enum_name {
            #( #variants, )*
        }

        impl #enum_name {
            pub fn as_str(&self) -> &'static str {
                match self {
                    #( #to_str_match_arms )*
                }
            }
        }

        impl std::fmt::Display for #enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl AsRef<str> for #enum_name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }
    }
}

fn pascal_case(s: impl AsRef<str>) -> String {
    s.as_ref()
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect()
}

pub fn field_names(ident: &Ident, rename: Option<&str>) -> (String, Ident) {
    let field_name =
        rename.map_or_else(|| ident.unraw().to_string(), str::to_owned);
    let variant_name = format_ident!("{}", pascal_case(&field_name));

    (field_name, variant_name)
}
