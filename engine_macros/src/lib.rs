use proc_macro::TokenStream;
use syn::{self, item::ItemStruct, parse_macro_input, token::Struct};
use quote::quote;

#[proc_macro_attribute]
pub fn component(item: TokenStream, args: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    
    quote! {
        impl #name {
            const ID: u32 = 4;
        }
    }.into()
}