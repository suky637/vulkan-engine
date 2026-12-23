use super::*;

#[derive(Debug, FromMeta)]
struct ComponentMacroArgs {
    #[darling(default)]
    generate_constructor: Option<bool>,
    //#[darling(default = || String::from("create"))]
    #[darling(default)]
    constructor_name: Option<String>,
}

pub fn component(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let _str_name = name.to_string();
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
