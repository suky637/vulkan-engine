use super::*;

#[derive(Debug, FromMeta)]
struct ArithmetizeArgs {
    #[darling(default)]
    exclude: Option<IdentTuple>,
    #[darling(with = parse_optional_type)]
    ty: Option<Type>
}

pub fn arithmetize(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let vis = &input.vis;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    
    let mut target_field_ident = None;
    let mut target_field_ty = None;
    
    if let Fields::Named(ref mut fields) = input.fields {
        for field in fields.named.iter_mut() {
            let attr_index = field
                .attrs
                .iter()
                .position(|attr| attr.path().is_ident("arithmetic"));
            
            if let Some(index) = attr_index {
                target_field_ident = Some(field.ident.clone().unwrap());
                target_field_ty = Some(field.ty.clone());
                // Remove extra attribute
                field.attrs.remove(index);
            }
        }
    }
    
    /*
    let target_field = input.fields.iter()
        .find(|f| f.attrs.iter().any(|attr| attr.path().is_ident("arithmetic")))
        .expect("No #[arithmetic] target field found");
    
    */
    let target_field_name = match target_field_ident {
        Some(field) => field,
        None => return syn::Error::new_spanned(
            &input.ident,
            "Missing required attribute marker #[arithmetic]"
        )
        .to_compile_error()
        .into()
    };
    
    //let target_field_name = target_field.ident.as_ref().unwrap();
    
    let attr_args = match NestedMeta::parse_meta_list(args.into()) {
        Ok(v) => v,
        Err(e) => return e.to_compile_error().into()
    };
    
    let args = match ArithmetizeArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => return e.write_errors().into()
    };
    
    let excluded_trait = args.exclude
            .map(|t| t.0
                .into_iter()
                .map(|id| id.to_string())
                .collect::<Vec<String>>()
            )
            .unwrap_or_default();
        
    let ty = match args.ty {
        Some(ty) => ty,
        None => match target_field_ty {
            Some(ty) => ty,
            None => parse_quote!(u32)
        }
    };
    
        
    let add = if !excluded_trait.contains(&"Add".to_string()) {
        Some(quote! {
            impl std::ops::Add<#ty> for #name {
                type Output = #name;
                fn add(mut self, rhs: #ty) -> Self::Output {
                    self.#target_field_name = self.#target_field_name.add(rhs);
                    self
                }
            }
            
            impl std::ops::Add<#name> for #ty {
                type Output = #name;
                fn add(self, rhs: #name) -> Self::Output {
                    rhs.add(self)
                }
            }
        })
    } else { None };
    
    let add_assign = if !excluded_trait.contains(&"AddAssign".to_string()) {
        Some(quote! {
            impl std::ops::AddAssign<#ty> for #name {
                fn add_assign(&mut self, rhs: #ty) {
                    self.current += rhs;
                }
            }
        })
    } else { None };
    
    let sub = if !excluded_trait.contains(&"Sub".to_string()) {
        Some(quote! {
            impl std::ops::Sub<#ty> for #name {
                type Output = #name;
                fn sub(mut self, rhs: #ty) -> Self::Output {
                    self.#target_field_name = self.#target_field_name.sub(rhs);
                    self
                }
            }
            
            impl std::ops::Sub<#name> for #ty {
                type Output = #name;
                fn sub(self, rhs: #name) -> Self::Output {
                    rhs.sub(self)
                }
            }
        })
    } else { None };
    
    let sub_assign = if !excluded_trait.contains(&"SubAssign".to_string()) {
        Some(quote! {
            impl std::ops::SubAssign<#ty> for #name {
                fn sub_assign(&mut self, rhs: #ty) {
                    self.current -= rhs;
                }
            }
        })
    } else { None };
    
    let mul = if !excluded_trait.contains(&"Mul".to_string()) {
        Some(quote! {
            impl std::ops::Mul<#ty> for #name {
                type Output = #name;
                fn mul(mut self, rhs: #ty) -> Self::Output {
                    self.#target_field_name = self.#target_field_name.mul(rhs);
                    self
                }
            }
            
            impl std::ops::Mul<#name> for #ty {
                type Output = #name;
                fn mul(self, rhs: #name) -> Self::Output {
                    rhs.mul(self)
                }
            }
        })
    } else { None };
    
    let mul_assign = if !excluded_trait.contains(&"MulAssign".to_string()) {
        Some(quote! {
            impl std::ops::MulAssign<#ty> for #name {
                fn mul_assign(&mut self, rhs: #ty) {
                    self.current *= rhs;
                }
            }
        })
    } else { None };
    
    let div = if !excluded_trait.contains(&"Div".to_string()) {
        Some(quote! {
            impl std::ops::Div<#ty> for #name {
                type Output = #name;
                fn div(mut self, rhs: #ty) -> Self::Output {
                    self.#target_field_name = self.#target_field_name.div(rhs);
                    self
                }
            }
            
            impl std::ops::Div<#name> for #ty {
                type Output = #name;
                fn div(self, rhs: #name) -> Self::Output {
                    rhs.div(self)
                }
            }
        })
    } else { None };
    
    let div_assign = if !excluded_trait.contains(&"DivAssign".to_string()) {
        Some(quote! {
            impl std::ops::DivAssign<#ty> for #name {
                fn div_assign(&mut self, rhs: #ty) {
                    self.current /= rhs;
                }
            }
        })
    } else { None };
    
    quote! {
        #input
        
        #add
        #add_assign
        #sub
        #sub_assign
        #mul
        #mul_assign
        #div
        #div_assign
    }.into()
}