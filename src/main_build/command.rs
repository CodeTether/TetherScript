//! Build-command CLI boundary and diagnostics.
use std::process;
pub(crate) fn execute(args: &[String]) {
    match super::run(args) {
        Ok(()) => {}
        Err(e) if e == "__help__" => super::print_help(),
        Err(e) => {
            eprintln!("tetherscript build: {}", e);
            process::exit(2);
        }
    }
}
