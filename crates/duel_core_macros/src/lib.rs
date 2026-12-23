//! `duel_core`'s derive macros. The types the generated code names are `duel_core`'s: only that crate can use them.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Expr, Fields, Lit, Meta};

/// Gives an enum of the card language a `CATALOGUE` constant: each variant's name, doc comment and fields (name or
/// position, type as written, doc comment), in the order they are declared.
#[proc_macro_derive(Catalogue)]
pub fn catalogue(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: &DeriveInput) -> syn::Result<Tokens> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`Catalogue` is for enums",
        ));
    };
    let variants = data.variants.iter().map(|v| {
        let name = v.ident.to_string();
        let doc = doc(&v.attrs);
        let fields = fields(&v.fields);
        quote! {
            crate::card::Variant { name: #name, doc: #doc, fields: &[#(#fields),*] }
        }
    });
    let ident = &input.ident;
    Ok(quote! {
        impl #ident {
            /// Every variant, as written: its name, doc comment and fields.
            pub const CATALOGUE: &'static [crate::card::Variant] = &[#(#variants),*];
        }
    })
}

fn fields(fields: &Fields) -> Vec<Tokens> {
    fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let name = f.ident.as_ref().map_or(i.to_string(), ToString::to_string);
            let ty = ty(&f.ty);
            let doc = doc(&f.attrs);
            quote! { crate::card::VariantField { name: #name, ty: #ty, doc: #doc } }
        })
        .collect()
}

/// A doc comment, joined in one paragraph; empty if there is none.
fn doc(attrs: &[Attribute]) -> String {
    let lines: Vec<String> = attrs
        .iter()
        .filter(|a| a.path().is_ident("doc"))
        .filter_map(|a| match &a.meta {
            Meta::NameValue(nv) => match &nv.value {
                Expr::Lit(l) => match &l.lit {
                    Lit::Str(s) => Some(s.value().trim().to_owned()),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect();
    lines.join(" ").trim().to_owned()
}

/// A type as written (from its path segments: the tokens' own text puts spaces around `<`).
fn ty(t: &syn::Type) -> String {
    match t {
        syn::Type::Path(p) => p
            .path
            .segments
            .iter()
            .map(|s| match &s.arguments {
                syn::PathArguments::AngleBracketed(a) => {
                    let inner: Vec<String> = a
                        .args
                        .iter()
                        .filter_map(|g| match g {
                            syn::GenericArgument::Type(t) => Some(ty(t)),
                            _ => None,
                        })
                        .collect();
                    format!("{}<{}>", s.ident, inner.join(", "))
                }
                _ => s.ident.to_string(),
            })
            .collect::<Vec<_>>()
            .join("::"),
        syn::Type::Tuple(t) => {
            let v: Vec<String> = t.elems.iter().map(ty).collect();
            format!("({})", v.join(", "))
        }
        syn::Type::Array(a) => format!("[{}; _]", ty(&a.elem)),
        _ => "?".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_str;

    fn parse_enum(s: &str) -> DeriveInput {
        parse_str(s).expect("valid Rust enum")
    }

    // --- doc() ---

    #[test]
    fn doc_no_attrs_is_empty() {
        assert_eq!(doc(&[]), "");
    }

    #[test]
    fn doc_single_line() {
        let input = parse_enum("enum Foo { /// Hello world\n A }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let attrs = &data.variants[0].attrs;
        assert_eq!(doc(attrs), "Hello world");
    }

    #[test]
    fn doc_multi_line_joined() {
        let input = parse_enum("enum Foo { /// Line one\n /// Line two\n A }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let attrs = &data.variants[0].attrs;
        assert_eq!(doc(attrs), "Line one Line two");
    }

    #[test]
    fn doc_trims_whitespace() {
        let input = parse_enum("enum Foo { ///   Padded   \n A }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let attrs = &data.variants[0].attrs;
        assert_eq!(doc(attrs), "Padded");
    }

    #[test]
    fn doc_ignores_non_doc_attrs() {
        let input = parse_enum("enum Foo { #[derive(Debug)]\n /// Doc\n A }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let attrs = &data.variants[0].attrs;
        assert_eq!(doc(attrs), "Doc");
    }

    // --- ty() ---

    #[test]
    fn ty_simple_path() {
        let input = parse_enum("enum Foo { A(u32) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "u32");
    }

    #[test]
    fn ty_qualified_path() {
        let input = parse_enum("enum Foo { A(std::collections::HashMap) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "std::collections::HashMap");
    }

    #[test]
    fn ty_generic() {
        let input = parse_enum("enum Foo { A(Vec<u32>) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "Vec<u32>");
    }

    #[test]
    fn ty_nested_generic() {
        let input = parse_enum("enum Foo { A(Option<Vec<String>>) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "Option<Vec<String>>");
    }

    #[test]
    fn ty_multi_generic_args() {
        let input = parse_enum("enum Foo { A(HashMap<String, u32>) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "HashMap<String, u32>");
    }

    #[test]
    fn ty_tuple() {
        let input = parse_enum("enum Foo { A((u32, String)) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "(u32, String)");
    }

    #[test]
    fn ty_array() {
        let input = parse_enum("enum Foo { A([u8; 32]) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "[u8; _]");
    }

    #[test]
    fn ty_reference_falls_back_to_question_mark() {
        let input = parse_enum("enum Foo { A(&u32) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let Fields::Unnamed(ref f) = data.variants[0].fields else {
            panic!()
        };
        assert_eq!(ty(&f.unnamed[0].ty), "?");
    }

    // --- fields() ---

    #[test]
    fn fields_named() {
        let input = parse_enum("enum Foo { A { x: u32, y: String } }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let result = fields(&data.variants[0].fields);
        assert_eq!(result.len(), 2);
        let s0 = result[0].to_string();
        let s1 = result[1].to_string();
        assert!(s0.contains("name : \"x\""), "{s0}");
        assert!(s0.contains("ty : \"u32\""), "{s0}");
        assert!(s1.contains("name : \"y\""), "{s1}");
        assert!(s1.contains("ty : \"String\""), "{s1}");
    }

    #[test]
    fn fields_unnamed_uses_position() {
        let input = parse_enum("enum Foo { A(u32, String) }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let result = fields(&data.variants[0].fields);
        assert_eq!(result.len(), 2);
        let s0 = result[0].to_string();
        let s1 = result[1].to_string();
        assert!(s0.contains("name : \"0\""), "{s0}");
        assert!(s0.contains("ty : \"u32\""), "{s0}");
        assert!(s1.contains("name : \"1\""), "{s1}");
        assert!(s1.contains("ty : \"String\""), "{s1}");
    }

    #[test]
    fn fields_unit_variant() {
        let input = parse_enum("enum Foo { A }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let result = fields(&data.variants[0].fields);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn fields_with_doc_comments() {
        let input = parse_enum("enum Foo { A { /// The x\n x: u32 } }");
        let Data::Enum(data) = &input.data else {
            panic!()
        };
        let result = fields(&data.variants[0].fields);
        assert_eq!(result.len(), 1);
        let s = result[0].to_string();
        assert!(s.contains("doc : \"The x\""), "{s}");
    }

    // --- expand() ---

    #[test]
    fn expand_simple_enum() {
        let input = parse_enum("enum Foo { A, B(u32) }");
        let result = expand(&input);
        assert!(result.is_ok());
        let tokens = result.unwrap().to_string();
        assert!(tokens.contains("CATALOGUE"), "{tokens}");
        assert!(tokens.contains("\"A\""), "{tokens}");
        assert!(tokens.contains("\"B\""), "{tokens}");
        assert!(tokens.contains("\"u32\""), "{tokens}");
    }

    #[test]
    fn expand_enum_with_docs() {
        let input = parse_enum("enum Foo { /// A docs\n A, /// B docs\n B }");
        let result = expand(&input);
        assert!(result.is_ok());
        let tokens = result.unwrap().to_string();
        assert!(tokens.contains("A docs"), "{tokens}");
        assert!(tokens.contains("B docs"), "{tokens}");
    }

    #[test]
    fn expand_non_enum_fails() {
        let input = parse_str::<DeriveInput>("struct Foo;").expect("valid struct");
        let result = expand(&input);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            err.to_string().contains("`Catalogue` is for enums"),
            "{err}"
        );
    }

    #[test]
    fn expand_enum_with_named_fields() {
        let input = parse_enum("enum Foo { A { x: u32, y: String } }");
        let result = expand(&input);
        assert!(result.is_ok());
        let tokens = result.unwrap().to_string();
        assert!(tokens.contains("\"x\""), "{tokens}");
        assert!(tokens.contains("\"y\""), "{tokens}");
        assert!(tokens.contains("\"u32\""), "{tokens}");
        assert!(tokens.contains("\"String\""), "{tokens}");
    }

    #[test]
    fn expand_enum_with_generic_field() {
        let input = parse_enum("enum Foo { A(Vec<u32>) }");
        let result = expand(&input);
        assert!(result.is_ok());
        let tokens = result.unwrap().to_string();
        assert!(tokens.contains("Vec<u32>"), "{tokens}");
    }
}
