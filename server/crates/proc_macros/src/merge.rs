use darling::FromDeriveInput;
use quote::format_ident;
use syn::{Field, Ident};

#[derive(FromDeriveInput)]
#[darling(supports(struct_named), attributes(merge))]
pub(super) struct Metadata {
    pub base_name: Ident,
    data: darling::ast::Data<(), Field>,
}

impl Metadata {
    pub fn edit_field(&self) -> Ident {
        format_ident!("{}EditField", self.base_name)
    }

    pub fn fields(self) -> Vec<Field> {
        self.data
            .take_struct()
            .expect("merge derives require a named struct")
            .fields
    }
}
