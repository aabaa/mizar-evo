use mizar_checker::source_structure_semantics::{
    SourceStructureSemanticsChecker, SourceStructureSemanticsOutput,
};
use mizar_resolve::{env::SymbolEnv, resolved_ast::ModuleId};
use mizar_syntax::SurfaceAst;

pub(in crate::runner) fn source_structure_semantics_output(
    ast: &SurfaceAst,
    module: ModuleId,
    symbols: &SymbolEnv,
) -> Result<SourceStructureSemanticsOutput, String> {
    if symbols.module_id() != &module {
        return Err("foreign source module".into());
    }
    SourceStructureSemanticsChecker::check_source(ast, symbols)
}

pub(in crate::runner) fn source_structure_semantics_detail_keys(
    ast: &SurfaceAst,
    module: ModuleId,
    symbols: &SymbolEnv,
) -> Vec<String> {
    match source_structure_semantics_output(ast, module, symbols) {
        Ok(output) => output
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.detail_key().to_owned())
            .collect(),
        Err(_) => {
            vec!["type_elaboration.checker.source_structure_semantics.invalid_payload".to_owned()]
        }
    }
}
