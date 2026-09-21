use crate::browser_agent::BrowserPage;

#[test]
fn traversal_restores_page_script_globals() {
    eprintln!("history trace: create host");
    let mut state = super::super::super::state::HostState::new();
    eprintln!("history trace: create first page");
    state.page = BrowserPage::from_html("mem://one", "<script>window.pageName='one';</script>");
    eprintln!("history trace: run first scripts");
    state.page.run_scripts().unwrap();
    eprintln!("history trace: navigate to second page");
    state
        .page
        .goto_html("mem://two", "<script>window.pageName='two';</script>");
    eprintln!("history trace: run second scripts");
    state.page.run_scripts().unwrap();
    eprintln!("history trace: navigate back");
    super::navigate(&mut state, "back").unwrap();
    eprintln!("history trace: check first page");
    assert_eq!(
        state.page.eval_js("window.pageName").unwrap().display(),
        "one"
    );
    eprintln!("history trace: navigate forward");
    super::navigate(&mut state, "forward").unwrap();
    eprintln!("history trace: check second page");
    assert_eq!(
        state.page.eval_js("window.pageName").unwrap().display(),
        "two"
    );
    eprintln!("history trace: finished");
}
