use syn::{Expr, ExprTuple, Ident};
use darling::{FromMeta, Error};

#[derive(Debug)]
pub struct IdentTuple(pub Vec<Ident>);
impl std::default::Default for IdentTuple {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl FromMeta for IdentTuple {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        match expr {
            Expr::Tuple(ExprTuple { elems, .. }) => {
                let mut idents = Vec::with_capacity(elems.len());
                
                for elem in elems {
                    if let Expr::Path(expr_path) = elem {
                        if let Some(ident) = expr_path.path.get_ident() {
                            idents.push(ident.clone());
                            continue;
                        }
                    }
                    return Err(Error::unexpected_expr_type(elem));
                }
                Ok(Self(idents))
            }
            Expr::Paren(expr_paren) => {
                if let Expr::Path(expr_path) = &*expr_paren.expr {
                    if let Some(ident) = expr_path.path.get_ident() {
                        return Ok(Self(vec![ident.clone()]))
                    }
                }
                Err(Error::unexpected_expr_type(&expr_paren.expr))
            }
            _ => Err(Error::unexpected_expr_type(expr))
        }
    }
}