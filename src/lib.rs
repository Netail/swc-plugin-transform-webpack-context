use swc_core::common::Mark;
use swc_core::ecma::ast::{
    ArrayLit, AssignExpr, AssignOp, AssignTarget, BlockStmt, CallExpr, Callee, Decl, Expr,
    ExprStmt, FnDecl, FnExpr, Function, Ident, IdentName, Lit, MemberProp, MetaPropKind, Number,
    ParenExpr, ReturnStmt, SimpleAssignTarget, Stmt,
};
use swc_core::ecma::visit::{fold_pass, Fold, FoldWith};
use swc_core::plugin::{plugin_transform, proxies::TransformPluginProgramMetadata};
use swc_core::{
    common::DUMMY_SP,
    ecma::ast::{MemberExpr, Program},
};

pub struct TransformVisitor {
    pub unresolved_mark: Option<Mark>,
}

impl TransformVisitor {
    fn replacement(&mut self) -> Expr {
        Expr::Paren(ParenExpr {
            span: DUMMY_SP,
            expr: Box::new(Expr::Call(CallExpr {
                callee: Callee::Expr(Box::new(Expr::Fn(FnExpr {
                    ident: None,
                    function: Box::new(Function {
                        params: Vec::new(),
                        decorators: Vec::new(),
                        span: DUMMY_SP,
                        ctxt: Default::default(),
                        body: Some(BlockStmt {
                            span: DUMMY_SP,
                            ctxt: Default::default(),
                            stmts: Vec::from([
                                Stmt::Decl(Decl::Fn(FnDecl {
                                    ident: Ident::new_no_ctxt("req".into(), DUMMY_SP),
                                    declare: false,
                                    function: Box::new(Function {
                                        params: Vec::new(),
                                        decorators: Vec::new(),
                                        span: DUMMY_SP,
                                        ctxt: Default::default(),
                                        body: Some(BlockStmt {
                                            span: DUMMY_SP,
                                            ctxt: Default::default(),
                                            stmts: Vec::new(),
                                        }),
                                        is_generator: false,
                                        is_async: false,
                                        type_params: None,
                                        return_type: None,
                                    }),
                                })),
                                Stmt::Expr(ExprStmt {
                                    span: DUMMY_SP,
                                    expr: Box::new(Expr::Assign(AssignExpr {
                                        span: DUMMY_SP,
                                        op: AssignOp::Assign,
                                        left: AssignTarget::Simple(SimpleAssignTarget::Member(
                                            MemberExpr {
                                                span: DUMMY_SP,
                                                obj: Box::new(Expr::Ident(Ident::new_no_ctxt(
                                                    "req".into(),
                                                    DUMMY_SP,
                                                ))),
                                                prop: MemberProp::Ident(IdentName::new(
                                                    "keys".into(),
                                                    DUMMY_SP,
                                                )),
                                            },
                                        )),
                                        right: Box::new(Expr::Fn(FnExpr {
                                            ident: Default::default(),
                                            function: Box::new(Function {
                                                params: Vec::new(),
                                                decorators: Vec::new(),
                                                span: DUMMY_SP,
                                                ctxt: Default::default(),
                                                body: Some(BlockStmt {
                                                    span: DUMMY_SP,
                                                    ctxt: Default::default(),
                                                    stmts: Vec::from([Stmt::Return(ReturnStmt {
                                                        span: DUMMY_SP,
                                                        arg: Some(Box::new(Expr::Array(
                                                            ArrayLit {
                                                                span: DUMMY_SP,
                                                                elems: Vec::new(),
                                                            },
                                                        ))),
                                                    })]),
                                                }),
                                                is_generator: false,
                                                is_async: false,
                                                type_params: None,
                                                return_type: None,
                                            }),
                                        })),
                                    })),
                                }),
                                Stmt::Expr(ExprStmt {
                                    span: DUMMY_SP,
                                    expr: Box::new(Expr::Assign(AssignExpr {
                                        span: DUMMY_SP,
                                        op: AssignOp::Assign,
                                        left: AssignTarget::Simple(SimpleAssignTarget::Member(
                                            MemberExpr {
                                                span: DUMMY_SP,
                                                obj: Box::new(Expr::Ident(Ident::new_no_ctxt(
                                                    "req".into(),
                                                    DUMMY_SP,
                                                ))),
                                                prop: MemberProp::Ident(IdentName::new(
                                                    "resolve".into(),
                                                    DUMMY_SP,
                                                )),
                                            },
                                        )),
                                        right: Box::new(Expr::Fn(FnExpr {
                                            ident: Default::default(),
                                            function: Box::new(Function {
                                                params: Vec::new(),
                                                decorators: Vec::new(),
                                                span: DUMMY_SP,
                                                ctxt: Default::default(),
                                                body: Some(BlockStmt {
                                                    span: DUMMY_SP,
                                                    ctxt: Default::default(),
                                                    stmts: Vec::new(),
                                                }),
                                                is_generator: false,
                                                is_async: false,
                                                type_params: None,
                                                return_type: None,
                                            }),
                                        })),
                                    })),
                                }),
                                Stmt::Expr(ExprStmt {
                                    span: DUMMY_SP,
                                    expr: Box::new(Expr::Assign(AssignExpr {
                                        span: DUMMY_SP,
                                        op: AssignOp::Assign,
                                        left: AssignTarget::Simple(SimpleAssignTarget::Member(
                                            MemberExpr {
                                                span: DUMMY_SP,
                                                obj: Box::new(Expr::Ident(Ident::new_no_ctxt(
                                                    "req".into(),
                                                    DUMMY_SP,
                                                ))),
                                                prop: MemberProp::Ident(IdentName::new(
                                                    "id".into(),
                                                    DUMMY_SP,
                                                )),
                                            },
                                        )),
                                        right: Box::new(Expr::Lit(Lit::Num(Number {
                                            span: DUMMY_SP,
                                            value: 0.,
                                            raw: Some("0".into()),
                                        }))),
                                    })),
                                }),
                                Stmt::Return(ReturnStmt {
                                    span: DUMMY_SP,
                                    arg: Some(Box::new(Expr::Ident(Ident {
                                        span: DUMMY_SP,
                                        ctxt: Default::default(),
                                        sym: "req".into(),
                                        optional: false,
                                    }))),
                                }),
                            ]),
                        }),
                        is_generator: false,
                        is_async: false,
                        type_params: None,
                        return_type: None,
                    }),
                }))),
                span: DUMMY_SP,
                ctxt: Default::default(),
                args: Vec::new(),
                type_args: None,
            })),
        })
    }

    fn should_replace(&mut self, n: &MemberExpr) -> bool {
        let Some(prop) = n.prop.as_ident() else {
            return false;
        };

        if let Some(obj_ident) = n.obj.as_ident() {
            if obj_ident.sym == "require" {
                if let Some(unresolved_mark) = self.unresolved_mark {
                    if !obj_ident.ctxt.has_mark(unresolved_mark) {
                        return false;
                    }
                }
                return prop.sym == "context";
            }
        }

        if let Some(meta_prop) = n.obj.as_meta_prop() {
            return meta_prop.kind == MetaPropKind::ImportMeta && prop.sym == "webpackContext";
        }

        false
    }
}

impl Fold for TransformVisitor {
    fn fold_expr(&mut self, expr: Expr) -> Expr {
        match expr {
            Expr::Call(call_expr) => {
                if let Some(mut_expr) = call_expr.callee.as_expr() {
                    if let Some(x) = mut_expr.as_member() {
                        if self.should_replace(x) {
                            return self.replacement();
                        }
                    }
                }

                Expr::Call(call_expr.fold_children_with(self))
            }

            _ => expr.fold_children_with(self),
        }
    }
}

#[plugin_transform]
pub fn process_transform(program: Program, metadata: TransformPluginProgramMetadata) -> Program {
    program.apply(fold_pass(TransformVisitor {
        unresolved_mark: Some(metadata.unresolved_mark),
    }))
}
