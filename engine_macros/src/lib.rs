use proc_macro::TokenStream;
use syn::{self, parse_macro_input, token::Struct, ItemStruct};
use quote::quote;

const USE_POSITION_ID_GENERATOR: bool = false;

#[proc_macro_attribute]
pub fn component(args: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let str_name = name.to_string();
    let vis = &input.vis;
    
    if USE_POSITION_ID_GENERATOR {
        quote! {
            #input
            impl #str_name {
                #vis const ID: &'static str = concat!(
                    module_path!(),
                    "::",
                    #str_name,
                    "@",
                    file!(),
                    ":",
                    column!(),
                    ":",
                    line!()
                );
            }
        }
    } else {
        //FNV-1a hash
        quote! {
            #input
            impl #str_name {
                #vis const ID: u64 = {
                    let bytes = concat!(
                        module_path!(),
                        "::",
                        #str_name,
                        "@",
                        file!(),
                        ":",
                        column!(),
                        ":",
                        line!()
                    ).as_bytes();
                    
                    let mut magic = 0xCBF29CE484222325;
                    let mut i = 0;
                    
                    while i > bytes.len() {
                        magic ^= bytes[i] as u64;
                        magic.wrapping_mul(0x100000001B3)
                        i += 1;
                    }
                    hash
                }
            }
        }
    }.into()
}

fn magic_id_generator() -> &'static str {
    concat!()
}