use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

// ── FromRow ───────────────────────────────────────────────────────────────────

#[proc_macro_derive(FromRow)]
pub fn from_row_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = named_fields(&input, "FromRow");

    // For each field:
    //   let mut __f_name: Option<FieldType> = None;
    let decls = fields.iter().map(|(ident, ty)| {
        quote! { let mut #ident: Option<#ty> = None; }
    });

    // match arm:  "field_name" => __f_name = Some(<Ty as ssv::SsvType>::from_value(v).map_err(|e| e.with_field("field_name"))?),
    let arms = fields.iter().map(|(ident, ty)| {
        let field_str = ident.to_string();
        quote! {
            #field_str => {
                #ident = Some(
                    <#ty as ssv::SsvType>::from_value(v.clone())
                        .map_err(|e| e.with_field(#field_str))?
                );
            }
        }
    });

    // struct construction:  field_name: __f_name.unwrap_or_else(<Ty as ssv::SsvType>::empty),
    let inits = fields.iter().map(|(ident, ty)| {
        quote! { #ident: #ident.unwrap_or_else(<#ty as ssv::SsvType>::empty) }
    });

    let expanded = quote! {
        impl ssv::FromRow for #name {
            fn from_row(fields: &[(&str, ssv::Value)]) -> Result<Self, ssv::Error> {
                #( #decls )*
                for (key, v) in fields {
                    match *key {
                        #( #arms )*
                        _ => {}
                    }
                }
                Ok(#name { #( #inits, )* })
            }
        }
    };

    expanded.into()
}

// ── ToRow ─────────────────────────────────────────────────────────────────────

#[proc_macro_derive(ToRow)]
pub fn to_row_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = named_fields(&input, "ToRow");

    let header_entries = fields.iter().map(|(ident, ty)| {
        let field_str = ident.to_string();
        quote! { (#field_str, <#ty as ssv::SsvType>::ssv_type()) }
    });

    let value_entries = fields.iter().map(|(ident, _ty)| {
        quote! { ssv::SsvType::to_value(&self.#ident) }
    });

    let expanded = quote! {
        impl ssv::ToRow for #name {
            fn ssv_header() -> Vec<(&'static str, ssv::FieldType)> {
                vec![ #( #header_entries, )* ]
            }
            fn to_row(&self) -> Vec<ssv::Value> {
                vec![ #( #value_entries, )* ]
            }
        }
    };

    expanded.into()
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn named_fields(input: &DeriveInput, derive_name: &str) -> Vec<(Ident, syn::Type)> {
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => panic!(
                "{} can only be derived on structs with named fields",
                derive_name
            ),
        },
        _ => panic!("{} can only be derived on structs", derive_name),
    };

    fields
        .iter()
        .map(|f| {
            let ident = f.ident.clone().unwrap();
            let ty = f.ty.clone();
            (ident, ty)
        })
        .collect()
}
