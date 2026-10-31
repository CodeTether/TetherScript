//! Source strings have no implicit filesystem origin; imports require file loading.
use super::*;
pub(in crate::plugin) fn parse(
    host: &PluginHost,
    name: String,
    source: &str,
) -> Result<LoadedPlugin, PluginError> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|e| PluginError::Lex {
            plugin: name.clone(),
            line: e.line,
            col: e.col,
            message: e.msg,
        })?;
    let program = Parser::new(tokens)
        .parse_program()
        .map_err(|e| PluginError::Parse {
            plugin: name.clone(),
            line: e.line,
            col: e.col,
            message: e.msg,
        })?;
    if !program.imports.is_empty() {
        return Err(initialization::error(
            &name,
            "file-relative imports require PluginHost::load_file".into(),
        ));
    }
    initialization::program(host, name, &program)
}
