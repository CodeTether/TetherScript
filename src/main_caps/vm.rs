//! VM capability grants.

use crate::main_caps::{browser, db, fs, provider, RunCaps};
use crate::{fs_cap, rpc_cap, vm::VM};

pub(crate) fn grant(vm: &mut VM, caps: &RunCaps<'_>) -> Result<(), String> {
    if let Some(root) = fs::root(caps.fs_grant, caps.full_access)? {
        vm.grant("fs", fs_cap::FsAuthority::new(&root));
    }
    if let Some(auth) = provider::authority(
        caps.provider_grant,
        caps.provider_key,
        caps.provider_vault,
        caps.full_access,
    )? {
        vm.grant("provider", auth);
    }
    if caps.full_access {
        vm.grant("vault", crate::provider_vault::vault_authority());
    }
    if let Some(auth) = db::authority(caps.db_grant)? {
        vm.grant("db", std::rc::Rc::new(auth));
    }
    if let Some(endpoint) = caps.rpc_grant {
        vm.grant("rpc", rpc_cap::RpcAuthority::new(endpoint));
    }
    if let Some(auth) = browser::authority(
        caps.browser_grant,
        caps.browser_origins,
        caps.browser_scopes,
    ) {
        vm.grant("browser", auth);
    }
    if let Some(authority) = crate::main_caps::gpu::authority() {
        vm.grant("gpu", authority);
    }
    Ok(())
}
