use super::*;

#[derive(Debug, FromMeta)]
struct EntityMacroArgs {
    #[darling(default)]
    generate_constructor: Option<bool>,
    //#[darling(default = || String::from("create"))]
    #[darling(default)]
    constructor_name: Option<String>,
}

pub fn entity(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let vis = &input.vis;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    
    if let Fields::Named(ref mut fields) = input.fields {
        fields.named.push(
            syn::Field::parse_named
                .parse2(quote! { #vis id: u64 })
                .unwrap(),
        );
    } else {
        return syn::Error::new_spanned(
            input,
            "#[entity] only supports structs with named fields for my sanity",
        )
        .to_compile_error()
        .into();
    }
    
    let original_fields: Vec<_> = match &input.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .filter(|f| f.ident.as_ref().unwrap() != "id")
            .collect(),
        _ => unreachable!(),
    };
    
    let attr_args = match NestedMeta::parse_meta_list(args.into()) {
        Ok(v) => v,
        Err(e) => return e.to_compile_error().into(),
    };

    let args = match EntityMacroArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => return e.write_errors().into(),
    };

    let constructor_name = format_ident!(
        "{}",
        match args.constructor_name.clone() {
            None => String::from("spawn"),
            Some(name) => name,
        }
    );

    let generate_constructor = match args.generate_constructor {
        None => true,
        Some(val) => val,
    };
    
    let field_names = original_fields.iter().map(|f| &f.ident);
    let field_types = original_fields.iter().map(|f| &f.ty);
    let field_names_clone = field_names.clone();
    
    let common = quote! {
        #[derive(Debug)]
        #input
    };
    
    match generate_constructor {
        true => quote! {
            #common 
            
            impl #impl_generics #name #ty_generics #where_clause {
                /// The default constructor for `Self`. Has one parameter per field excluding `component_id`, which is automatically set.
                #vis fn #constructor_name(#(#field_names: #field_types),*) -> Self {
                    let id = ENTITY_ID_ALLOCATOR.alloc();
                    Self {
                        #(#field_names_clone,)*
                        id,
                    }
                }
            }
        },
        false => common
    }.into()
}

pub fn initialize_entities_simple(_: TokenStream) -> TokenStream {
    quote! {
        /// A struct that counts `Entities` and assigns their IDs sequentially.
        pub struct SequentialEntityIdCounter(std::sync::atomic::AtomicU64);
        /// The global `Entity` ID counter and allocator.
        pub static ENTITY_ID_ALLOCATOR: SequentialEntityIdCounter = SequentialEntityIdCounter(
            std::sync::atomic::AtomicU64::new(0)
        );

        impl SequentialEntityIdCounter {
            /// Returns the current `ENTITY_ID_ALLOCATOR` value and then increments it by 1.
            pub fn alloc(&self) -> u64 {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            }

            pub fn count(&self) -> u64 {
                self.0.load(std::sync::atomic::Ordering::Relaxed)
            }
        }
    }.into()
}

pub fn initialize_entities_smart(_: TokenStream) -> TokenStream {
    quote! {
        /// A struct that handles `Entity` `ID` allocation.
        pub struct SmartEntityIdAllocator(std::sync::atomic::AtomicU64);
        /// The global `Entity` ID allocator.
        pub static ENTITY_ID_ALLOCATOR: SmartEntityIdCounter = SmartEntityIdCounter(
            std::sync::atomic::AtomicU64::new(0)
        );
        
        impl SmartEntityIdCounter {
            /// Returns a new `ID`.
            pub fn alloc(&self) -> u64 {
                todo!()
            }
            
            /// Frees and `ID` and returns it to the pool.
            pub fn free(&self, id: u64) {
                todo!()
            }

            /// Counts the number of currently assigned `ID`s.
            pub fn count(&self) -> u64 {
                todo!()
            }
        }
    }.into()
}

/*
#[derive(Debug, FromMeta)]
struct EntityConstructorArgs {
    #[darling(default)]
    active: Option<bool>
} 
*/

/// Provides an `id` variable containing the `ID` assigned to the `Entity`
pub fn entity_constructor(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let vis = &input.vis;
    
    /*
    let attr_args = match NestedMeta::parse_meta_list(args.into()) {
        Ok(v) => v,
        Err(e) => return e.to_compile_error().into()
    };
    
    let args  = match EntityConstructorArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => return e.write_errors().into()
    };
    
    let active = match args.active {
        Some(active) => active,
        None => false
    };

    let active_tok = quote! {
        let id = #id;
    };
    let active_stmt: Stmt = syn::parse2(active_tok).unwrap();
     */
    let id_tok = quote! {
        let id = ENTITY_ID_ALLOCATOR.alloc();
    };
    let id_stmt: Stmt = syn::parse2(id_tok).unwrap();

    input.block.stmts.insert(0, id_stmt);

    quote! {
        #input
    }
    .into()
}

