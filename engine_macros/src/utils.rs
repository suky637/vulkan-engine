use darling::{Error, FromMeta};
use syn::{Meta, Type, parse2};
use quote::quote;

pub fn parse_optional_type(meta: &Meta) -> darling::Result<Option<Type>> {
    let s = String::from_meta(meta)?;
    syn::parse_str::<syn::Type>(&s)
        .map(Some)
        .map_err(|e| Error::custom(e.to_string()).with_span(meta))
}
      
pub fn parse_type(meta: &Meta) -> darling::Result<Type> {
    let Meta::NameValue(nv) = meta else {
        return Err(darling::Error::unsupported_format("expected key = Type").with_span(meta));
    };
    //let tok = syn::parse2(quote::quote!(#nv.value));
    syn::parse2(quote::quote!(#nv.value))
    
    .map_err(|e| darling::Error::custom(e).with_span(&nv.value))
}