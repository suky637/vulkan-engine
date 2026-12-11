use darling::{FromMeta, ast::NestedMeta};
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    self, DeriveInput, Fields, Ident, ItemEnum, ItemFn, ItemStruct, Path, Stmt, parse::{Parse, Parser}, parse_macro_input, token::Struct,
};

#[derive(Debug, FromMeta)]
struct ComponentMacroArgs {
    #[darling(default)]
    generate_constructor: Option<bool>,
    //#[darling(default = || String::from("create"))]
    #[darling(default)]
    constructor_name: Option<String>,
}

/*
impl ToTokens for ComponentTypeIdMode {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let expanded = match self {
            Self::MagicU32 => quote! { ComponentTypeIdMode::MagicU32 },
            Self::MagicU64 => quote! { ComponentTypeIdMode::MagicU64 },
            Self::ProjectPosition => quote! { ComponentTypeIdMode::ProjectPosition },
        };
        tokens.extend(expanded)
    }
}
 */

/// ```text
/// Defines a struct as a `Component`, but does not implement the `Component` trait.
///
/// Provides the `component_id` and `active` fields, the `type_id` and `same_type_as` associated functions and the `boxed`, `is_active` and `id` methods.
/// Provides a default `create` constructor for the `Component` that takes each of the fields as parameters.
///
/// Automatically implements the `TypeComp` and `Debug trait.
/// ```
/// # Examples
/// ```
/// //Does not generate the default constructor
/// #[component(generate_constructor = false)]
/// struct MyComponent;
///
/// //Renames the default constructor to 'build'
/// #[component(constructor_name = "build"]
/// struct MySecondComponent;
/// ```
///
/// # Use
/// When using `generate_constructor = false` it is recommended to annotate the custom constructor with `#[component_constructor]` to ensure its `component_id` field is set to the correct value.
/// Provides the `active` field,
/// the `type_id` and `same_type_as` associated functions and the `boxed` and `id` methods.
/// Provides a default `create` constructor for the `Component` that takes each of the fields as parameters.
///
/// # Examples
/// ```text
/// //Does not generate the default constructor
/// #[component(generate_constructor = false)]
/// struct MyComponent;
///
/// //Renames the default constructor to 'build'
/// #[component(constructor_name = "build"]
/// struct MySecondComponent;
///  ```
///
/// # Use
/// When using `generate_constructor = false` it is recommended to annotate the custom constructor with `#[component_constructor]` to ensure its `component_id` field is set to the correct value.
#[proc_macro_attribute]
pub fn component(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let str_name = name.to_string();
    let vis = &input.vis;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    /*
    if let Fields::Named(ref mut fields) = input.fields {
        fields.named.push(
            syn::Field::parse_named
                .parse2(quote! { component_id: usize })
                .unwrap(),
        );
    } else {
        return syn::Error::new_spanned(
            input,
            "#[component] only supports structs with named fields for my sanity",
        )
        .to_compile_error()
        .into();
    }
 */ 
    if let Fields::Named(ref mut fields) = input.fields {
        fields.named.push(
            syn::Field::parse_named
                .parse2(quote! { active: bool })
                .unwrap(),
        );
    } else {
        return syn::Error::new_spanned(
            input,
            "#[component] only supports structs with named fields for my sanity",
        )
        .to_compile_error()
        .into();
    }

    let original_fields: Vec<_> = match &input.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            /*
            .filter(|f| {
                !(f.ident.as_ref().unwrap() == "component_id"
                    || f.ident.as_ref().unwrap() == "active")
            })
             */
            //.filter(|f| f.ident.as_ref().unwrap() != "component_id")
            .filter(|f| f.ident.as_ref().unwrap() != "active")
            .collect(),
        _ => unreachable!(),
    };

    let field_names = original_fields.iter().map(|f| &f.ident);
    let field_types = original_fields.iter().map(|f| &f.ty);
    let field_names_clone = field_names.clone();

    let attr_args = match NestedMeta::parse_meta_list(args.into()) {
        Ok(v) => v,
        Err(e) => return e.to_compile_error().into(),
    };

    let args = match ComponentMacroArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => return e.write_errors().into(),
    };

    let constructor_name = format_ident!(
        "{}",
        match args.constructor_name.clone() {
            None => String::from("create"),
            Some(name) => name,
        }
    );

    let generate_constructor = match args.generate_constructor {
        None => true,
        Some(val) => val,
    };

    let common = quote! {
        #[derive(engine_helpers::TypeComp, Debug)]
        #input

        impl #impl_generics #name #ty_generics #where_clause {
            /// Returns the `TypeId` of `Self`.
            #vis const fn type_id() -> std::any::TypeId {
                std::any::TypeId::of::<Self>()
            }
            /*
            /// Returns the component ID.
            
            #vis fn id(&self) -> usize {
                self.component_id
            }
            /// Returns the component ID.
            #vis fn component_id(&self) -> usize {
                self.id()
            } 
            */
            /*
            /// Compares the type of `Self` with that of another `Component`.
            #vis fn same_type_as(ty: std::any::TypeId) -> bool {
                Self::type_id() == ty
            }
             */
            /// Places the instance of `Self` into a `Box`.
            #vis fn boxed(self) -> std::boxed::Box<Self> {
                std::boxed::Box::new(self)
            }

            /// Returns whether the component is active or not.
            #vis fn is_active(&self) -> bool {
                self.active
            }
        }
    };

    match generate_constructor {
        true => quote! {
            #common

            impl #impl_generics #name #ty_generics #where_clause {
                /// The default constructor for `Self`. Has one parameter per field excluding `component_id`, which is automatically set.
                #vis fn #constructor_name(#(#field_names: #field_types),*) -> Self {
                    //let component_id = COMPONENT_ID_COUNTER.increment();
                    Self {
                        #(#field_names_clone,)*
                        //component_id,
                        active: false,
                    }
                }
            }
        },
        false => quote! {
            #common
        },
    }
    .into()
}

#[proc_macro_derive(TypeComp)]
pub fn type_comp_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    quote! {
        impl ::engine_helpers::TypeComp for #name {
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
    }
    .into()
}

/// Initializes some global data required for working with `Component`s.
/// Provides the global `COMPONENT_ID_COUNTER` variable that keeps track of the number of components and assigns their IDs. Currently deprecated.
/// ## Methods
/// ```
/// pub fn increment(&self) -> usize; // Returns the current counter value and then increments it by 1
/// pub fn count(&self) -> usize; // Returns the total amount of Components that have been created. This is not necessarily equal to the amount of Components in existence.
/// ```
#[proc_macro]
pub fn initialize_components(mode: TokenStream) -> TokenStream {
    /*
    let ident = parse_macro_input!(mode as Ident);
    let word_str = ident.to_string();

    let mode = match word_str.as_str().trim() {
        "U32" | "u32" | "MagicU32" => quote! { ComponentTypeIdMode::MagicU32 },
        "" | "U64" | "u64" | "MagicU64" =>quote! { ComponentTypeIdMode::MagicU64 },
        "ProjectPosition" | "Project" | "project" | "position" => quote! { ComponentTypeIdMode::ProjectPosition },
        _ => return syn::Error::new_spanned(&ident, "Expected 'u32', 'u64' or 'position'")
            .to_compile_error()
            .into()
    };
    //let mode = TokenStream::from(mode);
    //let mode = parse_macro_input!(mode as ItemEnum);
    //let mode = mode.to_tokens();

    quote! {
        enum ComponentTypeIdMode {
            MagicU32,
            MagicU64,
            ProjectPosition
        }
        pub const COMPONENT_TYPE_ID_MODE: ComponentTypeIdMode = #mode;
    }.into()

    /*
    match &path.segments.first() {
        Some(name) => {

        }
        None => return syn::Error::new_spanned(&path, "Expected enum of type ComponentTypeIdMode")
            .to_compile_error()
            .into()
    }
     */
      */

    quote! {
        /// A struct that counts components and assigns their IDs.
        pub struct ComponentIdCounter(std::sync::atomic::AtomicUsize);
        /// The global `Component` ID counter.
        pub static COMPONENT_ID_COUNTER: ComponentIdCounter = ComponentIdCounter(std::sync::atomic::AtomicUsize::new(0));

        impl ComponentIdCounter {
            /// Returns the current `COMPONENT_ID_COUNTER` value and then increments it by 1.
            pub fn increment(&self) -> usize {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            }

            /// Returns the current number of `Component`s.
            pub fn count(&self) -> usize {
                self.0.load(std::sync::atomic::Ordering::Relaxed)
            }
            /*
            pub fn decrement(&self) {
                self.o.fetch_sub
            }
             */
        }
    }.into()
}

#[derive(Debug, FromMeta)]
struct ComponentConstructorArgs {
    #[darling(default)]
    active: Option<bool>
}

/// Ensures that a custom constructor is ok. Provides the `active` variable.
/// # Usage
/// ```
/// // Sets the 'active' variable to true.
/// #[component_constructor(active = true)] 
/// fn my_constructor()
/// ```
#[proc_macro_attribute]
pub fn component_constructor(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let vis = &input.vis;
    
    let attr_args = match NestedMeta::parse_meta_list(args.into()) {
        Ok(v) => v,
        Err(e) => return e.to_compile_error().into()
    };
    
    let args  = match ComponentConstructorArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => return e.write_errors().into()
    };
    
    let active = match args.active {
        Some(active) => active,
        None => false
    };

    /*
    let component_id_tok = quote! {
        let component_id = COMPONENT_ID_COUNTER.increment();
    };
    let component_id_stmt = syn::parse2(component_id_tok).unwrap();
    input.block.stmts.insert(0, component_id_stmt);
     */

    let active_tok = quote! {
        let active = #active;
    };
    let active_stmt: Stmt = syn::parse2(active_tok).unwrap();

    input.block.stmts.insert(0, active_stmt);

    quote! {
        #input
    }
    .into()
}
