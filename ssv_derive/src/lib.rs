use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

// ── FromRow ───────────────────────────────────────────────────────────────────

#[proc_macro_derive(FromRow, attributes(ssv))]
pub fn from_row_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = named_fields(&input, "FromRow");

    // For each field:
    //   let mut __f_name: Option<FieldType> = None;
    let decls = fields.iter().map(|(ident, ty, _range)| {
        quote! { let mut #ident: Option<#ty> = None; }
    });

    // match arm:  "field_name" => __f_name = Some(<Ty as ssv::SsvType>::from_value(v).map_err(|e| e.with_field("field_name"))?),
    let arms = fields.iter().map(|(ident, ty, _range)| {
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
    let inits = fields.iter().map(|(ident, ty, _range)| {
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

#[proc_macro_derive(ToRow, attributes(ssv))]
pub fn to_row_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = named_fields(&input, "ToRow");

    let header_entries = fields.iter().map(|(ident, ty, range)| {
        let field_str = ident.to_string();
        let field_type = if let Some(range_str) = range {
            let (min_opt, max_opt) = parse_range_str(range_str);
            let min_tok = match min_opt {
                Some(s) => quote! { Some(#s.to_string()) },
                None => quote! { None },
            };
            let max_tok = match max_opt {
                Some(s) => quote! { Some(#s.to_string()) },
                None => quote! { None },
            };
            quote! {
                ssv::FieldType::Ranged(
                    Box::new(<#ty as ssv::SsvType>::ssv_type()),
                    #min_tok,
                    #max_tok,
                )
            }
        } else {
            quote! { <#ty as ssv::SsvType>::ssv_type() }
        };
        quote! { (#field_str, #field_type) }
    });

    let value_entries = fields.iter().map(|(ident, _ty, _range)| {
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

fn named_fields(input: &DeriveInput, derive_name: &str) -> Vec<(Ident, syn::Type, Option<String>)> {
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
            let range = parse_ssv_range(f);
            (ident, ty, range)
        })
        .collect()
}

fn parse_ssv_range(field: &syn::Field) -> Option<String> {
    for attr in &field.attrs {
        if attr.path().is_ident("ssv") {
            if let Ok(nested) = attr.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            ) {
                for meta in &nested {
                    if let syn::Meta::NameValue(nv) = meta {
                        if nv.path.is_ident("range") {
                            if let syn::Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Str(lit_str),
                                ..
                            }) = &nv.value
                            {
                                return Some(lit_str.value());
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Splits a range string like `"0..100"`, `"..100"`, `"0.."` into (min, max).
fn parse_range_str(range: &str) -> (Option<&str>, Option<&str>) {
    if let Some(idx) = range.find("..") {
        let min = &range[..idx];
        let max = &range[idx + 2..];
        (
            if min.is_empty() { None } else { Some(min) },
            if max.is_empty() { None } else { Some(max) },
        )
    } else {
        (None, None)
    }
}
